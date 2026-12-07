//! The Mission Control example site: a Rocket app that uses Mission Control as a library.
//!
//! `cargo run` starts the site. A folder with no `.env` (and no `DATABASE_URL` or
//! `IGNITE_SECRET_KEY` in the environment) starts in setup mode: only the installer wizard is
//! served, at `/mc-admin/install`. The wizard writes `.env` and asks for a restart; the process
//! then starts again in normal mode and serves the site, with the example's code-defined Event
//! post type and its Event details field group (see [`content`]).
//!
//! `cargo run -- db:seed` writes the example content (see [`seeders`]), as Laravel's
//! `php artisan db:seed`. Run it once the wizard has installed the site.

mod content;
mod seeders;

use mission_control::AppOptions;
use mission_control_app::restart::{Action, RestartHandle, RestartMethod, action, restart};
use mission_control_app::setup::{Mode, setup_rocket_with_restart};

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => rocket::execute(serve()),
        Some("db:seed") => std::process::exit(rocket::execute(seed())),
        Some(other) => {
            eprintln!(
                "Unknown command `{other}`. Run with no command to start the site, or with \
                 `db:seed` to write the example content."
            );
            std::process::exit(2);
        }
    }
}

/// The app's options: the example's code definitions, and Mission Control's bundled themes and
/// plugins, which the app restores when the install is missing them.
fn options() -> AppOptions {
    AppOptions {
        definitions: content::definitions(),
        bundled: Some(mission_control_app::install::bundle::embedded()),
        ..AppOptions::default()
    }
}

/// Runs the site, in setup mode or normal mode, and restarts into normal mode when the wizard
/// asks for it, as the prebuilt `mission-control-app` binary does.
async fn serve() {
    let handle = RestartHandle::new();
    let rocket = match Mode::from_environment() {
        Ok(Mode::Normal(config)) => mission_control::rocket_with_options(config, options()),
        Ok(Mode::Setup) => setup_rocket_with_restart(".", &handle),
        Err(e) => {
            eprintln!("The example site cannot start: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = rocket.launch().await {
        eprintln!("The example site stopped with an error: {e}");
        std::process::exit(1);
    }
    if handle.requested() {
        let (method, reason) = RestartMethod::detect();
        if action(true, method) != Action::Stop {
            restart(method, &reason);
        }
    }
}

/// Runs the seeders on the configured database, and gives the exit status.
async fn seed() -> i32 {
    let config = match mission_control_core::config::load() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("The seed needs an installed site (run the wizard first): {e}");
            return 1;
        }
    };
    let db = match orbit_orm::Database::connect(&config.database_url).await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("Could not open the database in DATABASE_URL: {e}");
            return 1;
        }
    };
    let seeder = match seeders::DatabaseSeeder::new(&db) {
        Ok(seeder) => seeder,
        Err(e) => {
            eprintln!("The seed could not start: {e}");
            return 1;
        }
    };
    match seeder.run().await {
        Ok(seeders::Outcome::Seeded) => {
            println!(
                "Seeded the example content: an author, a category, posts, a page and events."
            );
            0
        }
        Ok(seeders::Outcome::AlreadySeeded) => {
            println!("The example content is already there; nothing was written.");
            0
        }
        Err(e) => {
            eprintln!("The seed stopped: {e}");
            1
        }
    }
}
