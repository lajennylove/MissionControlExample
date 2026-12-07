//! The example's category, for the seeded posts.

use mission_control_core::content::{NewTerm, Taxonomy, Term};
use orbit_orm::Database;

use super::{SeedError, failed};

/// The category's name.
pub const CATEGORY_NAME: &str = "Mission Updates";

/// The category's slug.
pub const CATEGORY_SLUG: &str = "mission-updates";

/// Finds or creates the category.
pub async fn run(db: &Database) -> Result<Term, SeedError> {
    let category = Taxonomy::builtin("category").expect("category is built in");
    if let Some(term) = Term::find_by_slug(db, &category, CATEGORY_SLUG)
        .await
        .map_err(|e| failed("looking for the example category", e))?
    {
        return Ok(term);
    }
    let new = NewTerm {
        slug: CATEGORY_SLUG.to_owned(),
        description: "News from the example site's missions.".to_owned(),
        ..NewTerm::new(CATEGORY_NAME)
    };
    Term::create(db, &category, new)
        .await
        .map_err(|e| failed("creating the example category", e))
}
