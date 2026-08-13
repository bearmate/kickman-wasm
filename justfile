set shell := ["nu", "-c"]

data_dir := "data"
web_dir := "dist"
secret := `random binary 64 | encode base64`

# Show available recipes when running `just`.
default:
    @just --list

# Build everything required for deployment.
build: build-web build-server

# Build the Iced WASM frontend.
build-web:
    cd web; trunk build --release --dist '../{{web_dir}}' --public-url /app/

# Serve the frontend.
serve:
    cd web; trunk serve --open

# Build the Rocket server.
build-server:
    cargo build --release --package server

# Build everything and run the resulting server.
[env("KICKMAN_DATA_DIR", data_dir)]
[env("KICKMAN_WEB_DIR", web_dir)]
[env("ROCKET_SECRET_KEY", secret)]
run: build
    ./target/release/server

# Development server without rebuilding the frontend automatically.
[env("KICKMAN_DATA_DIR", data_dir)]
[env("KICKMAN_WEB_DIR", web_dir)]
[env("ROCKET_SECRET_KEY", secret)]
run-server:
    cargo run --package server

# Remove generated artifacts.
clean:
    cargo clean
    rm -rf '{{web_dir}}/web'

# Add a user to the database
[linux]
[env("KICKMAN_DATA_DIR", data_dir)]
add-user user:
    ./scripts/add-user.sh '{{user}}'
