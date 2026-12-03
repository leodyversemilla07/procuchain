use serde_json::{Value, json};

pub const EVENT_TYPES: &[&str] = &[
    "procurement_stage_updates",
    "procurement_corrections",
    "document_uploads",
    "account_security",
    "user_invitations",
    "system_announcements",
    "integrity_breach",
];

pub const CATEGORIES: &[(&str, &[(&str, &str)])] = &[
    (
        "Procurement",
        &[
            (
                "procurement_stage_updates",
                "Stage transitions, completions, and status changes",
            ),
            ("procurement_corrections", "Correction submissions and approvals"),
            ("document_uploads", "Document upload notifications"),
        ],
    ),
    (
        "Security",
        &[
            ("account_security", "Account lock/unlock and suspicious login alerts"),
            (
                "integrity_breach",
                "Data integrity breach alerts (critical/high severity)",
            ),
        ],
    ),
    (
        "System",
        &[
            ("user_invitations", "User invitation emails"),
            ("system_announcements", "System-wide announcements from administrators"),
        ],
    ),
];

pub fn defaults() -> Value {
    json!({
        "procurement_stage_updates": { "email": true, "push": true },
        "procurement_corrections": { "email": true, "push": true },
        "document_uploads": { "email": false, "push": true },
        "account_security": { "email": true, "push": true },
        "user_invitations": { "email": true, "push": false },
        "system_announcements": { "email": true, "push": true },
        "integrity_breach": { "email": true, "push": true },
    })
}

pub fn merged(saved: Option<&Value>) -> Value {
    let mut preferences = defaults();
    let Some(saved) = saved.and_then(Value::as_object) else {
        return preferences;
    };
    let Some(merged) = preferences.as_object_mut() else {
        return preferences;
    };

    for event_type in EVENT_TYPES {
        let Some(saved_channels) = saved.get(*event_type).and_then(Value::as_object) else {
            continue;
        };
        let Some(channels) = merged.get_mut(*event_type).and_then(Value::as_object_mut) else {
            continue;
        };

        for channel in ["email", "push"] {
            if let Some(value) = saved_channels.get(channel).and_then(Value::as_bool) {
                channels.insert(channel.to_owned(), Value::Bool(value));
            }
        }
    }

    preferences
}

pub fn categories() -> Value {
    let categories: serde_json::Map<String, Value> = CATEGORIES
        .iter()
        .map(|(category, events)| {
            let events = events
                .iter()
                .map(|(event_type, description)| ((*event_type).to_owned(), Value::String((*description).to_owned())))
                .collect();
            ((*category).to_owned(), Value::Object(events))
        })
        .collect();

    Value::Object(categories)
}

pub fn is_enabled(user: &crate::models::User, event_type: &str, channel: &str) -> bool {
    if channel == "email" && !user.email_notifications_enabled {
        return false;
    }

    merged(user.notification_preferences.as_ref())
        .get(event_type)
        .and_then(|channels| channels.get(channel))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn filtered_preferences(input: &Value) -> Value {
    let mut filtered = serde_json::Map::new();

    for event_type in EVENT_TYPES {
        let Some(channels) = input.get(*event_type).and_then(Value::as_object) else {
            continue;
        };
        let email = channels.get("email").and_then(Value::as_bool).unwrap_or(false);
        let push = channels.get("push").and_then(Value::as_bool).unwrap_or(false);
        filtered.insert((*event_type).to_owned(), json!({ "email": email, "push": push }));
    }

    Value::Object(filtered)
}
