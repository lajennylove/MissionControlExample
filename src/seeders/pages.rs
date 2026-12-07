//! A page about the example site.

use orbit_orm::Database;

use super::{SeedError, publish};

/// The page's title; its slug is made from it (`about-mission-control`).
pub const PAGE_TITLE: &str = "About Mission Control";

/// Publishes the page.
pub async fn run(db: &Database, author: i64) -> Result<(), SeedError> {
    publish(
        db,
        author,
        "page",
        PAGE_TITLE,
        "<p>This site is the Mission Control example: a Rocket app that uses Mission Control as \
         a library, with an Event post type defined in its code.</p>",
        "",
    )
    .await?;
    Ok(())
}
