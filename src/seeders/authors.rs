//! The example's author: a user with WordPress's `author` role, who writes the seeded content.

use ignite_panel::{authz, users};
use mission_control_core::users::AUTHOR;
use orbit_orm::Database;

use super::{SeedError, failed};

/// The author's username, shown as the author of the seeded content.
pub const AUTHOR_NAME: &str = "Ellen Ochoa";

/// The author's email, which signs in. `example.com` is reserved for examples.
pub const AUTHOR_EMAIL: &str = "ellen.ochoa@example.com";

/// Finds or creates the author, gives it the `author` role, and returns its id.
///
/// The password is random and never shown: to sign in as the author, an administrator sets a
/// new password on the admin's Users screen.
pub async fn run(db: &Database) -> Result<i64, SeedError> {
    let id = match users::find_by_email(db, AUTHOR_EMAIL)
        .await
        .map_err(|e| failed("looking for the example author", e))?
    {
        Some(user) => user.id,
        None => {
            let password = random_password();
            let user = users::create_user(db, AUTHOR_NAME, AUTHOR_EMAIL, &password)
                .await
                .map_err(|e| failed("creating the example author", e))?;
            user.id
        }
    };
    // The author's nicename (the `/author/{nicename}/` slug), as the installer sets it.
    mission_control_core::users::nicename::sync_nicenames(db)
        .await
        .map_err(|e| failed("setting the example author's nicename", e))?;
    // A role given twice is kept once.
    authz::assign_role(db, AUTHOR_EMAIL, AUTHOR)
        .await
        .map_err(|e| failed("giving the example author the author role", e))?;
    Ok(id)
}

/// A password nobody knows: two random UUIDs, 64 hexadecimal characters.
fn random_password() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}
