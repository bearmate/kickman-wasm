#!/usr/bin/env bash
set -euo pipefail

echo Initializing the kickman database with an admin user
echo

read -rp "Username: " username
echo
read -rp "Display Name: " display_name
echo
read -rsp "Password: " password
echo

salt="$(head -c 16 /dev/urandom | base64)"

password_hash="$(
    printf '%s' "$password" |
        argon2 "$salt" -id -e
)"

sqlite3 "/var/lib/kickman/kickman.db" \
    "INSERT INTO users (username, display_name, password_hash, role)
     VALUES ('$username', '$display_name', '$password_hash', 'admin');"
