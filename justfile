set shell := ["nu", "-c"]

export KICKMAN_DATA_DIR := "data"
export KICKMAN_WEB_DIR := "dist"
export ROCKET_SECRET_KEY := `random binary 64 | encode base64`

# Show available recipes when running `just`.
default:
    @just --list

# Build everything required for deployment.
build: build-web build-server

# Build the Iced WASM frontend.
build-web:
    cd web; trunk build --release --dist '../{{KICKMAN_WEB_DIR}}' --public-url /app/

# Serve the frontend.
serve:
    cd web; trunk serve --open

# Build the Rocket server.
build-server:
    cargo build --release --package server

# Build everything and run the resulting server.
run: build
    ./target/release/server

# Development server without rebuilding the frontend automatically.
run-server:
    cargo run --package server

# Remove generated artifacts.
clean:
    cargo clean
    rm -rf 'KICKMAN_WEB_DIR/web'

# Add a user to the database
add-user user role="manager":
    ./scripts/add-user.nu '{{user}}' '{{user}}' '{{role}}'
