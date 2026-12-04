use laravel::model::{create, update};
use laravel::prelude::*;

use crate::jobs::resolve_login_location::ResolveLoginLocation;
use crate::models::{BlockedIp, User, UserLoginLog};
use crate::services::{audit_streams, login_locations};

/// Device details detected from a request's user agent.
#[derive(Debug, Default, Clone)]
pub struct DeviceInfo {
    pub device_type: Option<String>,
    pub browser: Option<String>,
    pub platform: Option<String>,
}

/// Record a successful sign-in for the given user.
pub async fn log_success(user_id: i64, request: &Request) -> laravel::Result<()> {
    let ip_address = request.ip().to_string();
    let user_agent = request.header("user-agent").map(|agent| agent.to_owned());
    let device = detect_device(user_agent.as_deref());

    let log = create!(UserLoginLog {
        user_id: Some(user_id),
        ip_address,
        user_agent,
        device_type: device.device_type,
        browser: device.browser,
        platform: device.platform,
        location: None,
        successful: true,
        login_at: laravel::now(),
    })
    .await?;
    audit_streams::login_session(&log).await;
    resolve_location(&log).await;

    Ok(())
}

/// Record a failed sign-in attempt, linking it to the account when the email is known.
pub async fn log_failure(email: Option<&str>, request: &Request) -> laravel::Result<()> {
    let user_id = match email {
        Some(email) => User::query()
            .filter(User::email.eq(email))
            .first()
            .await?
            .map(|user| user.id),
        None => None,
    };

    let ip_address = request.ip().to_string();
    let user_agent = request.header("user-agent").map(|agent| agent.to_owned());
    let device = detect_device(user_agent.as_deref());

    let log = create!(UserLoginLog {
        user_id,
        ip_address,
        user_agent,
        device_type: device.device_type,
        browser: device.browser,
        platform: device.platform,
        location: None,
        successful: false,
        login_at: laravel::now(),
    })
    .await?;
    audit_streams::login_session(&log).await;

    Ok(())
}

/// Work out where the sign-in came from, without holding up the request.
async fn resolve_location(log: &UserLoginLog) {
    if login_locations::is_local_address(&log.ip_address) {
        return;
    }

    if let Err(error) = (ResolveLoginLocation {
        login_log_id: log.id,
        ip_address: log.ip_address.clone(),
    })
    .dispatch()
    .await
    {
        tracing::warn!(%error, login_log_id = log.id, "Failed to queue the login location lookup");
    }
}

/// Close the most recent open session of the given user.
pub async fn log_logout(user_id: i64) -> laravel::Result<()> {
    let login = UserLoginLog::query()
        .filter(UserLoginLog::user_id.eq(user_id))
        .filter(UserLoginLog::logout_at.is_null())
        .order_by(UserLoginLog::login_at.desc())
        .first()
        .await?;

    if let Some(mut login) = login {
        update!(login {
            logout_at: Some(laravel::now())
        })
        .await?;
    }

    Ok(())
}

/// Whether the given address currently has an active block.
pub async fn is_ip_blocked(ip_address: &str) -> laravel::Result<bool> {
    let blocks = BlockedIp::query()
        .filter(BlockedIp::ip_address.eq(ip_address))
        .filter(BlockedIp::is_active.eq(true))
        .filter(BlockedIp::expires_at.is_null() | BlockedIp::expires_at.gt(laravel::now()))
        .count()
        .await?;

    Ok(blocks > 0)
}

/// Detect the device, browser, and platform behind a user agent string.
pub fn detect_device(user_agent: Option<&str>) -> DeviceInfo {
    let Some(user_agent) = user_agent.map(str::trim).filter(|agent| !agent.is_empty()) else {
        return DeviceInfo::default();
    };

    let agent = user_agent.to_lowercase();

    let device_type = if agent.contains("ipad") || (agent.contains("android") && !agent.contains("mobile")) {
        Some("Tablet".to_owned())
    } else if agent.contains("mobi") || agent.contains("iphone") || agent.contains("ipod") {
        Some("Mobile".to_owned())
    } else if agent.contains("windows")
        || agent.contains("macintosh")
        || agent.contains("x11")
        || agent.contains("linux")
    {
        Some("Desktop".to_owned())
    } else {
        Some("Unknown".to_owned())
    };

    DeviceInfo {
        device_type,
        browser: detect_browser(user_agent),
        platform: detect_platform(user_agent),
    }
}

fn detect_browser(user_agent: &str) -> Option<String> {
    let agent = user_agent.to_lowercase();

    for (needle, name) in [
        ("edg/", "Edge"),
        ("opr/", "Opera"),
        ("chrome/", "Chrome"),
        ("firefox/", "Firefox"),
        ("safari/", "Safari"),
    ] {
        if let Some(index) = agent.find(needle) {
            let version = version_after(user_agent, index + needle.len());
            return Some(match version {
                Some(version) => format!("{name} {version}"),
                None => name.to_owned(),
            });
        }
    }

    None
}

fn detect_platform(user_agent: &str) -> Option<String> {
    let agent = user_agent.to_lowercase();

    if agent.contains("windows nt 10.0") {
        let chrome = version_after(user_agent, agent.find("chrome/").map(|index| index + 7).unwrap_or(0));
        let is_windows_11 = chrome
            .as_deref()
            .and_then(|version| version.split('.').next())
            .and_then(|major| major.parse::<u32>().ok())
            .is_some_and(|major| major >= 110);

        return Some(if is_windows_11 {
            "Windows 11".to_owned()
        } else {
            "Windows".to_owned()
        });
    }

    if agent.contains("windows") {
        return Some("Windows".to_owned());
    }

    if agent.contains("mac os x") || agent.contains("macintosh") {
        return Some("macOS".to_owned());
    }

    if agent.contains("android") {
        return Some("Android".to_owned());
    }

    if agent.contains("iphone") || agent.contains("ipad") || agent.contains("ipod") {
        return Some("iOS".to_owned());
    }

    if agent.contains("linux") {
        return Some("Linux".to_owned());
    }

    None
}

fn version_after(user_agent: &str, start: usize) -> Option<String> {
    let version: String = user_agent
        .get(start..)?
        .chars()
        .take_while(|character| character.is_ascii_digit() || *character == '.')
        .collect();

    if version.is_empty() { None } else { Some(version) }
}
