#!/bin/bash

# Debug test to see what the CLI generates

set -e

# Create temp directory
TEMP_DIR=$(mktemp -d)
echo "Created temp directory: $TEMP_DIR"

# Cleanup function
cleanup() {
    echo "Contents of lib.rs:"
    cat "$TEMP_DIR/leetcode-test/src/lib.rs" || echo "lib.rs not found"
    echo
    echo "Contents of generated file:"
    head -20 "$TEMP_DIR/leetcode-test/src/lc_0001_two_sum.rs" || echo "Generated file not found"
    echo
    echo "Files in src directory:"
    ls -la "$TEMP_DIR/leetcode-test/src/" || echo "src directory not found"
    echo
    echo "Cleaning up temp directory: $TEMP_DIR"
    rm -rf "$TEMP_DIR"
}

# Set trap to cleanup on exit
trap cleanup EXIT

# Create new Rust project
cd "$TEMP_DIR"
cargo new leetcode-test --lib
cd leetcode-test

# Copy utility files
cp "/Users/fgusmao/repos/leet-cli/src/common.rs" src/
cp "/Users/fgusmao/repos/leet-cli/src/solution_utils.rs" src/

echo "Files after copying utilities:"
ls -la src/

# Generate solution
"/Users/fgusmao/repos/leet-cli/cli/target/debug/leet" new https://leetcode.com/problems/two-sum/

echo "Done generating solution"