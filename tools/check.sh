#!/usr/bin/env bash
# Health check for the Discord Selfbot runtime.

set -euo pipefail

PRODUCT="Discord Selfbot"
MIN_SCHEMA=2

DEST="${LOCALAPPDATA:-$HOME/AppData/Local}/$PRODUCT"

fail() {
    printf '[fail] %s\n' "$*" >&2
    exit 1
}

ok() {
    printf '[ ok ] %s\n' "$*"
}

[[ -d "$DEST" ]]            || fail "install dir missing: $DEST"
[[ -f "$DEST/version" ]]    || fail "version marker missing"
[[ -f "$DEST/schema" ]]     || fail "schema marker missing"

schema_line="$(cat "$DEST/schema")"
schema="${schema_line#schema=}"

if (( schema < MIN_SCHEMA )); then
    fail "schema $schema below required $MIN_SCHEMA"
fi

ok "install dir: $DEST"
ok "version: $(cat "$DEST/version")"
ok "schema:  $schema"

exit 0
