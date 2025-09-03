# Install the CLI globally
install:
    cd cli && cargo install --path .

# Update the globally installed CLI binary
update: install

# Run tests
test:
    cargo test

# Check compilation
check:
    cargo check

# Format code
fmt:
    cargo fmt

# Run linter
clippy:
    cargo clippy

# Clean build artifacts
clean:
    cargo clean
    cd cli && cargo clean

# Build CLI in debug mode
build:
    cd cli && cargo build

# Build CLI in release mode
build-release:
    cd cli && cargo build --release
