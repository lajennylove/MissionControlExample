//! A few posts by the example author, in the example category.

use mission_control_core::content::{Taxonomy, Term};
use orbit_orm::Database;

use super::{SeedError, failed, publish};

/// The posts: title, excerpt and content.
pub const POSTS: [(&str, &str, &str); 3] = [
    (
        "Countdown to launch",
        "The crew is ready and the pad is clear.",
        "<p>The crew is ready and the pad is clear. Mission Control runs the last checks.</p>\n\
         <p>This post was written by the example's seed.</p>",
    ),
    (
        "Orbit reached",
        "Stable orbit, all systems nominal.",
        "<p>Stable orbit, all systems nominal. The next burn is in two hours.</p>",
    ),
    (
        "Welcome home, crew",
        "Splashdown at dawn.",
        "<p>Splashdown at dawn. The recovery ship has the crew on board.</p>",
    ),
];

/// Publishes the posts and files them in `category`.
pub async fn run(db: &Database, author: i64, category: &Term) -> Result<(), SeedError> {
    let taxonomy = Taxonomy::builtin("category").expect("category is built in");
    for (title, excerpt, content) in POSTS {
        let post = publish(db, author, "post", title, content, excerpt).await?;
        post.sync_terms(db, &taxonomy, &[category.term_taxonomy_id])
            .await
            .map_err(|e| failed(&format!("filing \"{title}\" in its category"), e))?;
    }
    Ok(())
}
