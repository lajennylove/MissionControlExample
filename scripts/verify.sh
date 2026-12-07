#!/usr/bin/env bash
# Checks the example's "Done when" clauses (plan, Tasks 14.1 and 14.2) end to end, on a fresh
# install in a new temporary folder:
#
#   14.1  `cargo run` starts in setup mode; after the wizard it serves the example's home page,
#         and the code-defined post type appears in the admin marked "defined in code".
#   14.2  the seed runs, and the REST API returns the posts, the page, the category, the author
#         and the events with their fields.
#
# Usage: scripts/verify.sh
#
# The database is SQLite in the temporary folder unless MariaDB or MySQL is named:
#   VERIFY_DB_DRIVER=mariadb VERIFY_DB_HOST=127.0.0.1 VERIFY_DB_PORT=3306 \
#   VERIFY_DB_USER=root VERIFY_DB_PASSWORD= VERIFY_DB_NAME=mc_example_1 scripts/verify.sh
# The MariaDB or MySQL database must exist and be empty; the `mysql` client is not needed.
#
# Other settings: VERIFY_PORT (default 8491), VERIFY_KEEP=1 (keep the temporary folder; the
# server is stopped either way), VERIFY_CREDS_FILE=path (write the administrator's email
# and password there, owner-only, to sign in to a kept install later). The administrator's
# password is random and never printed.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
port="${VERIFY_PORT:-8491}"
base="http://localhost:${port}"
driver="${VERIFY_DB_DRIVER:-sqlite}"
site_title="Mission Control Example"
admin_user="admin"
admin_email="admin@example.com"
admin_password="$(python3 -I -c 'import secrets; print(secrets.token_urlsafe(18))')"

if [[ -n "${VERIFY_CREDS_FILE:-}" ]]; then
    mkdir -p "$(dirname "$VERIFY_CREDS_FILE")"
    (umask 077 && printf 'ADMIN_EMAIL=%s\nADMIN_PASSWORD=%s\n' "$admin_email" "$admin_password" \
        >"$VERIFY_CREDS_FILE")
    chmod 600 "$VERIFY_CREDS_FILE"
fi

work="$(mktemp -d "${TMPDIR:-/tmp}/mc-example-verify.XXXXXX")"
install="$work/site"
mkdir -p "$install"
jar="$work/cookies.txt"
log="$work/server.log"
server_pid=""

cleanup() {
    if [[ -n "$server_pid" ]] && kill -0 "$server_pid" 2>/dev/null; then
        kill "$server_pid" 2>/dev/null || true
        wait "$server_pid" 2>/dev/null || true
    fi
    # The restart replaces the process, so the pid stays the same; stop anything still on the port.
    local left
    left="$(lsof -ti "tcp:${port}" -sTCP:LISTEN 2>/dev/null || true)"
    if [[ -n "$left" ]]; then kill $left 2>/dev/null || true; fi
    if [[ "${VERIFY_KEEP:-0}" != "1" ]]; then rm -rf "$work"; else echo "Kept $work"; fi
}
trap cleanup EXIT

passed=0
pass() { passed=$((passed + 1)); echo "ok   $1"; }
fail() {
    echo "FAIL $1" >&2
    echo "--- last lines of the server log ($log)" >&2
    tail -n 30 "$log" >&2 || true
    exit 1
}

# The value of the hidden input `name` in the HTML on stdin.
hidden() {
    python3 -I -c '
import re, sys
name = sys.argv[1]
m = re.search(r"name=\"" + re.escape(name) + r"\" value=\"([^\"]*)\"", sys.stdin.read())
print(m.group(1) if m else "")
' "$1"
}

# Waits until GET $1 answers status $2 (up to $3 seconds).
wait_for() {
    local url="$1" want="$2" seconds="$3" got=""
    for _ in $(seq "$seconds"); do
        got="$(curl -s -o /dev/null -w '%{http_code}' "$url" || true)"
        [[ "$got" == "$want" ]] && return 0
        sleep 1
    done
    return 1
}

if lsof -ti "tcp:${port}" -sTCP:LISTEN >/dev/null 2>&1; then
    echo "Port ${port} is in use; stop what listens there or set VERIFY_PORT." >&2
    exit 1
fi

echo "Building the example"
(cd "$repo" && cargo build --quiet)

# ---------------------------------------------------------------------------------------------
# 14.1: setup mode, the wizard, the home page, the code-defined type in the admin.

echo "Starting \`cargo run\` in $install (no .env)"
(cd "$install" && ROCKET_PORT="$port" ROCKET_ADDRESS=127.0.0.1 \
    exec cargo run --quiet --manifest-path "$repo/Cargo.toml") >"$log" 2>&1 &
server_pid=$!

wait_for "$base/mc-admin/install" 200 600 || fail "the installer answers at /mc-admin/install"
location="$(curl -s -o /dev/null -w '%{redirect_url}' "$base/")"
[[ "$location" == *"/mc-admin/install" ]] || fail "setup mode: / redirects to the installer (got '$location')"
grep -q "runs in setup mode" "$log" || fail "setup mode: the log says it runs in setup mode"
pass "cargo run starts in setup mode (/ redirects to /mc-admin/install)"

page="$(curl -s -c "$jar" -b "$jar" "$base/mc-admin/install")"
nonce="$(hidden mc_nonce <<<"$page")"
[[ -n "$nonce" ]] || fail "the installer's form carries its token"

if [[ "$driver" == "sqlite" ]]; then
    step1="$(curl -sL -c "$jar" -b "$jar" "$base/mc-admin/install?step=1" \
        --data-urlencode "mc_nonce=$nonce" --data-urlencode "driver=sqlite")"
else
    step1="$(curl -sL -c "$jar" -b "$jar" "$base/mc-admin/install?step=1" \
        --data-urlencode "mc_nonce=$nonce" --data-urlencode "driver=$driver" \
        --data-urlencode "dbname=${VERIFY_DB_NAME:?set VERIFY_DB_NAME}" \
        --data-urlencode "uname=${VERIFY_DB_USER:-root}" \
        --data-urlencode "pwd=${VERIFY_DB_PASSWORD:-}" \
        --data-urlencode "dbhost=${VERIFY_DB_HOST:-127.0.0.1}" \
        --data-urlencode "dbport=${VERIFY_DB_PORT:-3306}")"
fi
choice="$(hidden database_choice <<<"$step1")"
[[ -n "$choice" ]] || fail "the database step ($driver) moves on to the site step"
pass "wizard step 1: the $driver database is accepted"

finished="$(curl -sL -c "$jar" -b "$jar" "$base/mc-admin/install?step=2" \
    --data-urlencode "mc_nonce=$nonce" --data-urlencode "database_choice=$choice" \
    --data-urlencode "weblog_title=$site_title" --data-urlencode "user_name=$admin_user" \
    --data-urlencode "admin_password=$admin_password" \
    --data-urlencode "admin_password2=$admin_password" \
    --data-urlencode "admin_email=$admin_email")"
grep -qi "success" <<<"$finished" || fail "wizard step 2 finishes the install"
[[ -f "$install/.env" ]] || fail "the wizard wrote .env"
pass "wizard step 2: installed, .env written"

# The restart into normal mode: the installer's path then answers WordPress's "Already Installed".
for _ in $(seq 120); do
    home_status="$(curl -s -o "$work/home.html" -w '%{http_code}' "$base/" || true)"
    [[ "$home_status" == "200" ]] && break
    sleep 1
done
[[ "${home_status:-}" == "200" ]] || fail "after the wizard, / answers 200 (got ${home_status:-none})"
grep -q "$site_title" "$work/home.html" || fail "the home page shows the site title"
pass "after the wizard the site serves its home page (\"$site_title\")"

login="$(curl -s -c "$jar" -b "$jar" "$base/mc-admin/login")"
token="$(hidden _token <<<"$login")"
status="$(curl -s -o /dev/null -w '%{http_code}' -c "$jar" -b "$jar" "$base/mc-admin/login" \
    --data-urlencode "_token=$token" --data-urlencode "email=$admin_email" \
    --data-urlencode "password=$admin_password")"
[[ "$status" == "303" ]] || fail "the administrator signs in (got $status)"
pass "the administrator signs in"

sidebar="$(curl -s -b "$jar" "$base/mc-admin/post")"
grep -q 'href="/mc-admin/event"' <<<"$sidebar" || fail "the admin's menu has Events"
types="$(curl -s -b "$jar" "$base/mc-admin/post-types")"
python3 -I -c '
import re, sys
html = sys.stdin.read()
rows = [r for r in re.findall(r"<tr\b.*?</tr>", html, re.S) if "Events" in r]
sys.exit(0 if any("Defined in code" in r for r in rows) else 1)
' <<<"$types" || fail "Post Types lists Events as \"Defined in code\""
groups="$(curl -s -b "$jar" "$base/mc-admin/field-groups")"
python3 -I -c '
import re, sys
html = sys.stdin.read()
rows = [r for r in re.findall(r"<tr\b.*?</tr>", html, re.S) if "Event details" in r]
sys.exit(0 if any("Defined in code" in r for r in rows) else 1)
' <<<"$groups" || fail "Field Groups lists Event details as \"Defined in code\""
form="$(curl -s -b "$jar" "$base/mc-admin/event/new")"
grep -q "Event details" <<<"$form" || fail "the new event screen shows the Event details fields"
pass "the admin lists the Event type and its field group as \"Defined in code\""

# ---------------------------------------------------------------------------------------------
# 14.2: the seed, then the REST API.

out="$(cd "$install" && cargo run --quiet --manifest-path "$repo/Cargo.toml" -- db:seed)"
grep -q "^Seeded" <<<"$out" || fail "db:seed runs (said: $out)"
again="$(cd "$install" && cargo run --quiet --manifest-path "$repo/Cargo.toml" -- db:seed)"
grep -q "already there" <<<"$again" || fail "a second db:seed writes nothing (said: $again)"
pass "db:seed runs, and a second run writes nothing"

# Each check: the route, and a Python expression over `items` (the JSON list) that must be true.
check_rest() {
    local route="$1" expr="$2" what="$3" body
    body="$(curl -s "$base/mc-json/mc/v2/$route")"
    python3 -I -c '
import json, sys
items = json.loads(sys.stdin.read())
sys.exit(0 if isinstance(items, list) and eval(sys.argv[1]) else 1)
' "$expr" <<<"$body" || fail "REST $route: $what (got: ${body:0:400})"
    pass "REST /mc-json/mc/v2/$route returns $what"
}

check_rest "posts?per_page=100" '
{"Countdown to launch", "Orbit reached", "Welcome home, crew"} <= {i["title"]["rendered"] for i in items}' \
    "the three seeded posts"
check_rest "posts?per_page=100" '
all(len(i["categories"]) == 1 for i in items if i["title"]["rendered"] in ("Countdown to launch", "Orbit reached", "Welcome home, crew"))' \
    "the posts filed in a category"
check_rest "pages" 'any(i["slug"] == "about-mission-control" for i in items)' "the seeded page"
check_rest "categories" 'any(i["slug"] == "mission-updates" and i["count"] == 3 for i in items)' \
    "the seeded category, with its three posts"
check_rest "users" 'any(i["name"] == "Ellen Ochoa" for i in items)' "the seeded author"
check_rest "event" '
sorted(i["title"]["rendered"] for i in items) == ["Launch day open house", "Splashdown watch party"]' \
    "the two seeded events"
check_rest "event" '
all(i["acf"]["venue"] and i["acf"]["starts_on"] and i["acf"]["tickets_url"].startswith("https://example.com/") for i in items)' \
    "the events with their Event details fields"

echo "All $passed checks passed."
