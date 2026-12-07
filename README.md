# MissionControlExample

An example site built on Mission Control, the RocketBoost CMS. It is a Rocket app that uses Mission Control as a library: it starts the same app as the prebuilt binary, and adds an Event post type and its Event details field group, defined in its code.

Part of the RocketBoost family: [Propel](https://github.com/lajennylove/Propel) (templates), [Ignite](https://github.com/lajennylove/Ignite) (admin panel) and [Orbit](https://github.com/lajennylove/Orbit) (ORM).

## Dependencies

Mission Control is not released yet, so the example depends on it by git, pinned to one revision of its `dev` branch (see `Cargo.toml`). It uses three of its crates, all from that revision:

- `mission-control`, the library entry point, which builds the app;
- `mission-control-app`, for setup mode, the installer wizard and the restart into normal mode;
- `mission-control-core`, for the code-defined post type and field group, and for the seeders.

Ignite (`ignite-panel` 0.7.5), Orbit (`orbit-orm` 0.4) and Rocket (0.5.2) come from crates.io, in the versions Mission Control uses. You need Rust stable (edition 2024).

## Install

```sh
cargo run
```

With no `.env` in the folder, the site starts in setup mode. Open <http://127.0.0.1:8000/mc-admin/install> and follow the wizard:

1. **Database:** SQLite (the default, a `database.sqlite` file in this folder), MySQL, MariaDB or PostgreSQL. A MySQL, MariaDB or PostgreSQL database must exist and be empty.
2. **Site and administrator:** the site title, and the administrator's username, password and email.
3. **Finished:** the wizard creates the tables and the administrator, writes `.env`, and restarts the site in normal mode.

The site is then at <http://127.0.0.1:8000/>, and the admin at <http://127.0.0.1:8000/mc-admin>, where you sign in with the administrator's email and password. For another port, set `ROCKET_PORT`, for example `ROCKET_PORT=8123 cargo run`.

`.env.example` lists what the wizard writes to `.env` and the optional settings. `.env`, the SQLite file and the `themes/`, `plugins/` and `uploads/` folders the install creates are git-ignored.

## The code-defined post type

`src/content.rs` defines the Event post type and its Event details field group (venue, start date, tickets URL) with Mission Control's builders, as Poet and ACF Composer define them in a WordPress theme. `src/main.rs` gives them to the app in `AppOptions::definitions`, so they are registered at every start. The admin's Post Types and Field Groups screens list them as "Defined in code", locked: change them in the code, not in the admin.

## Example content

```sh
cargo run -- db:seed
```

Run it once the wizard has installed the site, as Laravel's `php artisan db:seed`. The seeders in `src/seeders/` add:

- an author, Ellen Ochoa (`ellen.ochoa@example.com`), with the `author` role. Her password is random and never shown: to sign in as her, set a new password on the admin's Users screen;
- a category, Mission Updates;
- three posts by the author, in that category;
- a page, About Mission Control;
- two events, with their Event details fields.

Everything is published, so the REST API lists it without signing in:

```sh
curl http://127.0.0.1:8000/mc-json/mc/v2/posts
curl http://127.0.0.1:8000/mc-json/mc/v2/pages
curl http://127.0.0.1:8000/mc-json/mc/v2/categories
curl http://127.0.0.1:8000/mc-json/mc/v2/users
curl http://127.0.0.1:8000/mc-json/mc/v2/event
```

Each event's fields are in its `acf` field. The seed runs once: a second run says the content is already there and writes nothing.

## Checks

```sh
cargo test                # the code definitions
scripts/verify.sh         # the whole path, on a fresh install in a temporary folder
```

`scripts/verify.sh` runs `cargo run` in a new folder with no `.env`, checks setup mode, drives the wizard, checks the home page and the admin's "Defined in code" listings, runs `db:seed` twice, and checks the REST API. It uses SQLite by default, and port 8491 (`VERIFY_PORT`). For MariaDB or MySQL, give an empty database:

```sh
VERIFY_DB_DRIVER=mariadb VERIFY_DB_HOST=127.0.0.1 VERIFY_DB_PORT=3306 \
VERIFY_DB_USER=root VERIFY_DB_PASSWORD= VERIFY_DB_NAME=mc_example scripts/verify.sh
```

It needs `curl`, `python3` and `lsof`, and stops the server when it ends.

## License

GPL-2.0-or-later, like WordPress. See `LICENSE`. Copyright (c) 2026 Jenny Martinez.
