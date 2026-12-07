use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::model::update;

use crate::jobs::publish_user_registration::PublishUserRegistration;
use crate::models::User;
use crate::services::{multichain::MultiChain, streams};

/// The roles that hold a blockchain address, with the permissions each one needs.
const ROLES: &[(&str, &[&str], &[&str])] = &[
    (
        "admin",
        &["admin", "send", "receive", "create", "issue", "mine", "activate"],
        &["admin", "write", "read"],
    ),
    (
        "bac_secretariat",
        &["send", "receive", "create", "issue", "activate"],
        &["admin", "write", "read"],
    ),
    ("bac_chairman", &["send", "receive"], &["write", "read"]),
    ("hope", &["send", "receive"], &["write", "read"]),
];

/// Set up the MultiChain node for the procurement system. Running it again is safe.
#[command("multichain:setup")]
pub async fn setup(
    console: &mut Console,
    multichain: Inject<MultiChain>,
    /// Only check the connection to the node.
    #[arg(long)]
    check: bool,
) -> laravel::Result<()> {
    let info = multichain.get_info().await?;
    let chain = info
        .get("chainname")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    let protocol = info
        .get("protocol")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    console.success(format!("Connected to MultiChain {chain} ({protocol})."));

    if check {
        return Ok(());
    }

    create_streams(&mut *console, &multichain).await?;
    let addresses = setup_addresses(&mut *console, &multichain).await?;
    grant_permissions(&mut *console, &multichain, &addresses).await?;
    update_user_addresses(&mut *console, &multichain, &addresses).await?;

    console.new_line();
    console.success("MultiChain setup completed.");

    Ok(())
}

/// Create every stream the application publishes to, and subscribe to them.
async fn create_streams(console: &mut Console, multichain: &MultiChain) -> laravel::Result<()> {
    console.info("Creating procurement streams...");

    for stream in streams::STREAMS {
        if multichain.stream_exists(stream.id).await {
            console.line(format!(" Stream '{}' already exists", stream.id));
        } else {
            multichain
                .create_stream(stream.id, stream.description, "procuchain")
                .await?;
            console.line(format!(" Created stream '{}'", stream.id));
        }

        if let Err(error) = multichain.subscribe(stream.id).await {
            tracing::warn!(%error, stream = stream.id, "Failed to subscribe to a stream");
        }
    }

    Ok(())
}

/// Give every role an address, reusing the one it already holds when it is still valid.
async fn setup_addresses(console: &mut Console, multichain: &MultiChain) -> laravel::Result<Vec<(String, String)>> {
    console.info("Setting up blockchain addresses...");

    let mut addresses = Vec::new();

    for (role, _, _) in ROLES {
        let existing = User::query()
            .filter(User::role.eq(Some((*role).to_owned())))
            .filter(User::blockchain_address.is_not_null())
            .get()
            .await?;

        let mut address = None;
        for user in &existing {
            let candidate = user.blockchain_address.as_deref().unwrap_or_default();
            if candidate.is_empty() {
                continue;
            }
            if multichain.validate_address(candidate).await.unwrap_or(false) {
                address = Some(candidate.to_owned());
                console.line(format!(" Reusing the address of the {role}"));
                break;
            }
        }

        let address = match address {
            Some(address) => address,
            None => {
                let address = multichain.new_address().await?;
                console.line(format!(" Generated an address for {role}"));
                address
            }
        };

        addresses.push(((*role).to_owned(), address));
    }

    Ok(addresses)
}

/// Give every role the permissions its work needs.
async fn grant_permissions(
    console: &mut Console,
    multichain: &MultiChain,
    addresses: &[(String, String)],
) -> laravel::Result<()> {
    console.info("Granting permissions...");

    for (role, address) in addresses {
        let Some((_, global, stream)) = ROLES.iter().find(|(name, _, _)| name == role) else {
            continue;
        };

        for permission in *global {
            match multichain.grant(address, permission).await {
                Ok(()) => console.line(format!(" Granted '{permission}' to {role}")),
                Err(error) => tracing::warn!(%error, permission, role, "Failed to grant a permission"),
            }
        }

        for definition in streams::STREAMS {
            let stream_name = definition.id;
            for permission in *stream {
                let permission = format!("{stream_name}.{permission}");
                if let Err(error) = multichain.grant(address, &permission).await {
                    tracing::warn!(%error, %permission, role, "Failed to grant a stream permission");
                }
            }
        }
    }

    Ok(())
}

/// Store the addresses on the users who hold the role, and record the change on the chain.
async fn update_user_addresses(
    console: &mut Console,
    multichain: &MultiChain,
    addresses: &[(String, String)],
) -> laravel::Result<()> {
    console.info("Updating the blockchain addresses of the users...");

    for (role, address) in addresses {
        let users = User::query().filter(User::role.eq(Some(role.clone()))).get().await?;

        for mut user in users {
            if user.blockchain_address.as_deref() == Some(address.as_str()) {
                continue;
            }

            let previous_address = user.blockchain_address.clone();
            update!(user {
                blockchain_address: Some(address.clone())
            })
            .await?;
            console.line(format!(" Updated the address of {}", user.email));

            if let Err(error) = (PublishUserRegistration {
                user: user.clone(),
                registered_by: "multichain:setup".to_owned(),
                previous_address,
            })
            .dispatch()
            .await
            {
                tracing::warn!(%error, user_id = user.id, "Failed to queue the user registration");
            }
        }
    }

    let _ = multichain;

    Ok(())
}
