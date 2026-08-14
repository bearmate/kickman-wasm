#!/usr/bin/env nu

def main [username: string, display_name: string, role: string] {
    let password = input --suppress-output "Password: "
    print ""

    let salt = random binary 16 | encode base64

    let password_hash = (
        $password
        | ^argon2 $salt -id -e
        | str trim
    )

    let db = ($env.KICKMAN_DATA_DIR | path join "kickman.db")

    (
        ^sqlite3 $db
            ".parameter init"
            $".parameter set :username '($username)'"
            $".parameter set :display_name '($display_name)'"
            $".parameter set :password_hash '($password_hash)'"
            $".parameter set :role '($role)'"
            "
            INSERT INTO users (username, display_name, password_hash, role)
            VALUES (:username, :display_name, :password_hash, :role);
            "
    )
}
