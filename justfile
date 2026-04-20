set shell := ["powershell", "-NoLogo", "-Command"]

fmt:
    cargo fmt --all

check:
    cargo check --workspace

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
    cargo test --workspace

run:
    cargo run -p server

metadata:
    cargo metadata --no-deps --format-version 1
