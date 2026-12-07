//! Events, the example's code-defined post type, with their Event details fields.

use mission_control_core::types::{Registry, update_field};
use orbit_orm::Database;
use serde_json::{Value, json};

use super::{SeedError, failed, publish};
use crate::content::EVENT;

/// An event to seed: its title, content and Event details.
pub struct SeedEvent {
    /// The title.
    pub title: &'static str,
    /// The content.
    pub content: &'static str,
    /// The `venue` field.
    pub venue: &'static str,
    /// The `starts_on` field, as ACF's date picker stores it: `Ymd`.
    pub starts_on: &'static str,
    /// The `tickets_url` field.
    pub tickets_url: &'static str,
}

/// The events.
pub const EVENTS: [SeedEvent; 2] = [
    SeedEvent {
        title: "Launch day open house",
        content: "<p>Watch the launch with the team, and tour the control room.</p>",
        venue: "Building 30, Mission Control Center",
        starts_on: "20270315",
        tickets_url: "https://example.com/tickets/open-house",
    },
    SeedEvent {
        title: "Splashdown watch party",
        content: "<p>Follow the recovery live on the big screen.</p>",
        venue: "Visitor Center Theater",
        starts_on: "20270402",
        tickets_url: "https://example.com/tickets/watch-party",
    },
];

/// Publishes the events and writes their fields through `registry`, as ACF's `update_field`.
pub async fn run(db: &Database, registry: &Registry, author: i64) -> Result<(), SeedError> {
    for event in &EVENTS {
        let post = publish(db, author, EVENT, event.title, event.content, "").await?;
        let fields: [(&str, Value); 3] = [
            ("venue", json!(event.venue)),
            ("starts_on", json!(event.starts_on)),
            ("tickets_url", json!(event.tickets_url)),
        ];
        for (name, value) in fields {
            let written = update_field(db, registry, &post, name, value)
                .await
                .map_err(|e| failed(&format!("writing {name} of \"{}\"", event.title), e))?;
            if !written {
                return Err(SeedError(format!(
                    "no field group defines `{name}` for events"
                )));
            }
        }
    }
    Ok(())
}
