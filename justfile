set shell := ["nu", "-c"]

export KICKMAN_DATA_DIR := "data"
export KICKMAN_WEB_DIR := "dist"

export ROCKET_LOG_LEVEL := "normal"

# Show available recipes when running `just`.
default:
    @just --list

# Build everything required for deployment.
build: build-web build-server

# Build the Iced WASM frontend.
build-web:
    cd web; trunk build --dist '../{{KICKMAN_WEB_DIR}}' --public-url /app/

# Serve the frontend.
serve:
    cd web; trunk serve --open

# Build the Rocket server.
build-server:
    cargo build --package server

# Build everything and run the resulting server.
run: build
    ./target/debug/server

# Development server without rebuilding the frontend automatically.
run-server:
    cargo run --package server

# Remove generated artifacts.
clean:
    cargo clean
    rm -rf 'KICKMAN_WEB_DIR/web'

# Add a user to the database
add-user user role="manager":
    nu ./scripts/add-user.nu '{{user}}' '{{user}}' '{{role}}'

# Deploy everything
deploy:
    #!/usr/bin/env nu

    rm -rf deploy
    mkdir deploy
    mkdir deploy/frontend

    cross build --release --package server --target aarch64-unknown-linux-gnu
    cp target/aarch64-unknown-linux-gnu/release/server deploy/kickman-server

    cd web
    trunk build --release --dist '../deploy/frontend' --public-url /app/
    cd ..

    cp scripts/install.sh deploy/
    cp scripts/update.sh deploy/
    cp scripts/initialize.sh deploy/
    cp scripts/update-players.sh deploy/
    cp scripts/kickman.service deploy/
    cp scripts/kickman.toml deploy/

    tar -czf kickman-aarch64.tar.gz -C deploy .
    rm -rf deploy
