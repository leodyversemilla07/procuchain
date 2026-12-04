use laravel::cache;
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::models::UserLoginLog;
use crate::notifications::{NewLocationLogin, deliver};

/// How long a resolved location stays cached.
const GEO_TTL: Duration = Duration::from_secs(24 * 60 * 60);
/// How long a user's known locations are remembered.
const KNOWN_LOCATIONS_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// The place an address resolves to.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Geolocation {
    #[serde(rename = "countryCode")]
    pub country_code: Option<String>,
    #[serde(rename = "regionName")]
    pub region: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub isp: Option<String>,
}

impl Geolocation {
    /// The label the login log and the notification show.
    pub fn label(&self) -> String {
        let mut parts = Vec::new();

        if let Some(city) = self.city.as_deref().filter(|city| !city.is_empty()) {
            parts.push(city.to_owned());
        }
        if let Some(region) = self.region.as_deref().filter(|region| !region.is_empty()) {
            parts.push(region.to_owned());
        }
        if let Some(country) = self.country.as_deref().filter(|country| !country.is_empty()) {
            parts.push(country.to_owned());
        }

        if parts.is_empty() {
            "Unknown Location".to_owned()
        } else {
            parts.join(", ")
        }
    }

    /// Whether the place matches a place the user has logged in from before.
    fn matches(&self, known: &Geolocation) -> bool {
        self.country_code == known.country_code && self.city == known.city
    }
}

/// Resolve where a login came from, record it, and warn the user about a new place.
pub async fn resolve(login_log_id: i64, ip_address: &str) -> laravel::Result<()> {
    let Some(log) = UserLoginLog::query().find(login_log_id).await? else {
        return Ok(());
    };
    let Some(user_id) = log.user_id else {
        return Ok(());
    };

    let Some(location) = geolocation(ip_address).await else {
        return Ok(());
    };
    let label = location.label();
    if label == "Unknown Location" {
        return Ok(());
    }

    let mut log = log;
    update!(log {
        location: Some(label.clone())
    })
    .await?;

    let known = known_locations(user_id).await;
    if known.iter().any(|place| location.matches(place)) {
        return Ok(());
    }

    remember_location(user_id, &location).await;

    let previous_logins = UserLoginLog::query()
        .filter(UserLoginLog::user_id.eq(user_id))
        .filter(UserLoginLog::successful.eq(true))
        .filter(UserLoginLog::id.ne(login_log_id))
        .count()
        .await?;
    if previous_logins == 0 {
        return Ok(());
    }

    let Some(user) = crate::models::User::query()
        .filter(crate::models::User::id.eq(user_id))
        .first()
        .await?
    else {
        return Ok(());
    };
    if !crate::services::notification_preferences::is_enabled(&user, "account_security", "email")
        && !crate::services::notification_preferences::is_enabled(&user, "account_security", "push")
    {
        return Ok(());
    }

    deliver(
        NewLocationLogin {
            location: label,
            ip_address: ip_address.to_owned(),
            user_agent: log.user_agent.clone(),
            login_time: log.login_at.format("%Y-%m-%dT%H:%M:%SZ"),
        },
        std::slice::from_ref(&user),
    )
    .await;

    Ok(())
}

/// Look up where an address is, remembering the answer for a day.
async fn geolocation(ip_address: &str) -> Option<Geolocation> {
    let key = format!("geo_ip:{ip_address}");

    cache::remember(&key, GEO_TTL, || async {
        let response = match client::get(format!(
            "https://ip-api.com/json/{ip_address}?fields=status,message,country,countryCode,region,regionName,city,isp"
        ))
        .timeout(5.seconds())
        .await
        {
            Ok(response) => response,
            Err(error) => {
                tracing::warn!(%error, ip_address, "Failed to fetch the geolocation of an address");
                return Ok(None);
            }
        };

        if !response.successful() {
            return Ok(None);
        }

        let body: serde_json::Value = response.json().unwrap_or_default();
        if body["status"].as_str() != Some("success") {
            return Ok(None);
        }

        Ok(Some(Geolocation {
            country_code: body["countryCode"].as_str().map(str::to_owned),
            region: body["regionName"].as_str().map(str::to_owned),
            city: body["city"].as_str().map(str::to_owned),
            country: body["country"].as_str().map(str::to_owned),
            isp: body["isp"].as_str().map(str::to_owned),
        }))
    })
    .await
    .ok()
    .flatten()
}

/// The places the user has logged in from before.
async fn known_locations(user_id: i64) -> Vec<Geolocation> {
    cache::get::<Vec<Geolocation>>(&format!("user_known_locations:{user_id}"))
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Remember a place the user logged in from.
async fn remember_location(user_id: i64, location: &Geolocation) {
    let mut known = known_locations(user_id).await;
    known.push(location.clone());

    if let Err(error) = cache::put(&format!("user_known_locations:{user_id}"), &known, KNOWN_LOCATIONS_TTL).await {
        tracing::warn!(%error, "Failed to remember the login location");
    }
}

/// Whether an address belongs to the local network.
pub fn is_local_address(ip_address: &str) -> bool {
    let address = ip_address.trim();

    if address == "::1" || address == "127.0.0.1" || address == "localhost" {
        return true;
    }
    if let Some(rest) = address.strip_prefix("::ffff:") {
        return is_local_address(rest);
    }
    if let Some(prefix) = address.strip_prefix("10.") {
        return prefix.parse::<u8>().is_ok();
    }
    if address.starts_with("192.168.") || address.starts_with("169.254.") {
        return true;
    }
    if let Some(rest) = address.strip_prefix("172.")
        && let Some(second) = rest.split('.').next().and_then(|octet| octet.parse::<u8>().ok())
    {
        return (16..=31).contains(&second);
    }

    false
}
