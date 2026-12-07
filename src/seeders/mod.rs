//! The example content, as Laravel's `database/seeders`: `DatabaseSeeder` calls one seeder per
//! kind of content, in order, and `db:seed` runs it (Laravel's `php artisan db:seed`).
//!
//! The content: an author, a category, three posts by the author in that category, a page, and
//! two events with their Event details fields. Everything is published, so the REST API lists it
//! without signing in.
//!
//! The seed runs on an installed site (after the wizard): it needs the tables and the roles the
//! installer makes. It runs once: the last step stores the option [`SEEDED_OPTION`], and a seed
//! that finds it says so and writes nothing, so running it again does not add a second copy. The
//! author and the category are found or created (Laravel's `firstOrCreate`), so a seed stopped
//! by an error can be run again.

mod authors;
mod categories;
mod events;
mod pages;
mod posts;

use std::fmt;
use std::sync::Arc;

use mission_control_core::content::{Post, PostStatus, get_option, set_option};
use mission_control_core::rest::posts::PostTypes;
use mission_control_core::rest::terms::Taxonomies;
use mission_control_core::types::Registry;
use orbit_orm::Database;

/// The option the seed stores when it has finished: the time it ran, in UTC.
pub const SEEDED_OPTION: &str = "mc_example_seeded";

/// A seeder failed: what it was doing, and the error.
#[derive(Debug)]
pub struct SeedError(pub String);

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SeedError {}

/// A [`SeedError`] that says what failed, and why.
pub(crate) fn failed(what: &str, e: impl fmt::Display) -> SeedError {
    SeedError(format!("{what}: {e}"))
}

/// What the seed did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The content was written.
    Seeded,
    /// The site was seeded before; nothing was written.
    AlreadySeeded,
}

/// Laravel's `DatabaseSeeder`: runs every seeder, in order.
pub struct DatabaseSeeder<'a> {
    db: &'a Database,
    /// The example's post types and field groups, so the events' fields are written as ACF's
    /// `update_field` writes them.
    registry: Registry,
}

impl<'a> DatabaseSeeder<'a> {
    /// A seeder on `db`, with the example's code definitions registered.
    pub fn new(db: &'a Database) -> Result<Self, SeedError> {
        let registry = Registry::new(Arc::new(PostTypes::new()), Arc::new(Taxonomies::new()));
        for def in crate::content::definitions() {
            registry
                .register(def)
                .map_err(|e| failed("registering the example's definitions", e))?;
        }
        Ok(Self { db, registry })
    }

    /// Runs the seeders, unless the site was seeded before.
    pub async fn run(&self) -> Result<Outcome, SeedError> {
        let seeded = get_option(self.db, SEEDED_OPTION)
            .await
            .map_err(|e| failed("reading whether the example was seeded", e))?;
        if seeded.is_some() {
            return Ok(Outcome::AlreadySeeded);
        }
        let author = authors::run(self.db).await?;
        let news = categories::run(self.db).await?;
        posts::run(self.db, author, &news).await?;
        pages::run(self.db, author).await?;
        events::run(self.db, &self.registry, author).await?;
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        set_option(self.db, SEEDED_OPTION, &serde_json::json!(now))
            .await
            .map_err(|e| failed("storing that the example was seeded", e))?;
        Ok(Outcome::Seeded)
    }
}

/// Publishes a post of `post_type` by `author_id`, dated now.
pub(crate) async fn publish(
    db: &Database,
    author_id: i64,
    post_type: &str,
    title: &str,
    content: &str,
    excerpt: &str,
) -> Result<Post, SeedError> {
    let post = mission_control_core::content::NewPost {
        status: PostStatus::Publish,
        title: title.to_owned(),
        content: content.to_owned(),
        excerpt: excerpt.to_owned(),
        published_at: Some(chrono::Utc::now().naive_utc()),
        ..mission_control_core::content::NewPost::new(author_id, post_type)
    };
    Post::create(db, post)
        .await
        .map_err(|e| failed(&format!("creating the {post_type} \"{title}\""), e))
}
