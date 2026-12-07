//! The example's content model, defined in code as Poet and ACF Composer define one in a theme:
//! an Event post type and its Event details field group.
//!
//! They are given to the app in `AppOptions::definitions`, so they are registered at every start
//! and the admin's Post Types and Field Groups screens list them locked, "Defined in code". The
//! seeders register the same definitions to write the events' fields.

use mission_control_core::types::code::{Field, FieldGroup, PostType};
use mission_control_core::types::{Definition, LocationOperator, LocationParam, Support};

/// The Event post type's slug, its REST base and the field group's location.
pub const EVENT: &str = "event";

/// The Event details field group's key, made from its name as ACF Composer makes it.
pub const EVENT_DETAILS: &str = "group_event";

/// The definitions of the example's code: the Event post type and its field group.
pub fn definitions() -> Vec<Definition> {
    vec![event_post_type().into(), event_details().into()]
}

/// The Event post type: public, with an archive at `/events/`, served by the REST API at
/// `/mc-json/mc/v2/event`.
fn event_post_type() -> mission_control_core::types::PostTypeDef {
    PostType::new(EVENT)
        .public(true)
        .show_in_rest(true)
        .archive_slug("events")
        .menu_icon("dashicons-calendar")
        .supports([
            Support::Title,
            Support::Editor,
            Support::Excerpt,
            Support::Thumbnail,
        ])
        .field_group(EVENT_DETAILS)
        .build()
        .expect("the Event post type is valid")
}

/// The Event details field group, on every event, shown in the REST API's `acf` field.
fn event_details() -> mission_control_core::types::FieldGroupDef {
    FieldGroup::new(EVENT)
        .title("Event details")
        .field(
            Field::text("venue")
                .required(true)
                .instructions("Where the event takes place."),
        )
        .field(Field::date_picker("starts_on").required(true))
        .field(Field::url("tickets_url").label("Tickets URL"))
        .location(LocationParam::PostType, LocationOperator::Is, EVENT)
        .show_in_rest(true)
        .build()
        .expect("the Event details field group is valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mission_control_core::types::Origin;

    #[test]
    fn the_definitions_are_marked_as_code() {
        let definitions = definitions();
        assert_eq!(definitions.len(), 2);
        for def in &definitions {
            assert!(matches!(def.origin(), Origin::Code), "{}", def.key());
        }
    }

    #[test]
    fn the_event_type_and_its_fields_are_named_as_documented() {
        let event = event_post_type();
        assert_eq!(event.labels.name, "Events");
        assert_eq!(event.labels.singular_name, "Event");
        assert!(event.show_in_rest);

        let details = event_details();
        assert_eq!(details.key, EVENT_DETAILS);
        assert!(details.show_in_rest);
        let keys: Vec<_> = details.fields.iter().map(|f| f.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "field_event_venue",
                "field_event_starts_on",
                "field_event_tickets_url"
            ]
        );
    }
}
