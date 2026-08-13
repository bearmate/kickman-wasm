#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "Usage: $0 <username>" >&2
    exit 1
fi

username="$1"

read -rsp "Password: " password
echo

salt="$(head -c 16 /dev/urandom | base64)"

password_hash="$(
    printf '%s' "$password" |
        argon2 "$salt" -id -e
)"

sqlite3 "${KICKMAN_DATA_DIR}/kickman.db" \
    "INSERT INTO users (username, display_name, password_hash, role)
     VALUES ('$username', '$username', '$password_hash', 'admin');"
