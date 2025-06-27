#!/bin/bash

# Test script to verify automatic utility file creation

set -e

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

# Create temp directory
TEMP_DIR=$(mktemp -d)
print_status "Created temp directory: $TEMP_DIR"

# Cleanup function
cleanup() {
    print_status "Cleaning up temp directory: $TEMP_DIR"
    rm -rf "$TEMP_DIR"
}

# Set trap to cleanup on exit
trap cleanup EXIT

# Create new Rust project (without any utility files)
print_status "Creating new Rust project WITHOUT utility files..."
cd "$TEMP_DIR"
cargo new test-project --lib
cd test-project

print_status "Files before CLI run:"
ls -la src/

# Generate solution using CLI (should auto-create utility files)
print_status "Running CLI to generate solution..."
"/Users/fgusmao/repos/leet-cli/cli/target/debug/leet" new https://leetcode.com/problems/two-sum/

print_status "Files after CLI run:"
ls -la src/

# Verify utility files were created
if [ -f "src/common.rs" ]; then
    print_success "✅ common.rs was created automatically"
else
    echo "❌ common.rs was not created"
    exit 1
fi

if [ -f "src/solution_utils.rs" ]; then
    print_success "✅ solution_utils.rs was created automatically"
else
    echo "❌ solution_utils.rs was not created"
    exit 1
fi

# Verify lib.rs includes the utility modules
if grep -q "pub mod common" src/lib.rs; then
    print_success "✅ common module added to lib.rs"
else
    echo "❌ common module not added to lib.rs"
    exit 1
fi

if grep -q "pub mod solution_utils" src/lib.rs; then
    print_success "✅ solution_utils module added to lib.rs"
else
    echo "❌ solution_utils module not added to lib.rs"
    exit 1
fi

# Test compilation
print_status "Testing compilation..."
if cargo check; then
    print_success "✅ Code compiles successfully with auto-created files"
else
    echo "❌ Compilation failed"
    exit 1
fi

print_success "🎉 All tests passed! CLI automatically creates utility files."