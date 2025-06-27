#!/bin/bash

# Test script that creates a project and leaves it for inspection

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_highlight() {
    echo -e "${PURPLE}[HIGHLIGHT]${NC} $1"
}

# Get the directory where this script is located
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLI_PATH="$SCRIPT_DIR/cli/target/debug/leet"

# Check if CLI binary exists
if [ ! -f "$CLI_PATH" ]; then
    print_error "CLI binary not found at $CLI_PATH"
    print_status "Building CLI..."
    cd "$SCRIPT_DIR/cli"
    cargo build
    cd "$SCRIPT_DIR"
fi

# Create test project directory
PROJECT_NAME="leetcode-inspection-$(date +%Y%m%d-%H%M%S)"
print_status "Creating test project: $PROJECT_NAME"

# Create the project in current directory
cargo new "$PROJECT_NAME" --lib
cd "$PROJECT_NAME"

print_success "✅ Created new Rust project at: $(pwd)"

print_status "Project structure before CLI:"
tree . 2>/dev/null || find . -type f | sort

echo
print_status "=== TESTING CLI FUNCTIONALITY ==="

# Test 1: Generate Two Sum problem
print_status "1. Generating Two Sum solution..."
"$CLI_PATH" new https://leetcode.com/problems/two-sum/

# Test 2: Generate Add Two Numbers problem  
print_status "2. Generating Add Two Numbers solution..."
"$CLI_PATH" new https://leetcode.com/problems/add-two-numbers/

# Test 3: Generate Valid Parentheses problem
print_status "3. Generating Valid Parentheses solution..."
"$CLI_PATH" new https://leetcode.com/problems/valid-parentheses/

echo
print_status "=== VERIFICATION ==="

# Check compilation
print_status "Testing compilation..."
if cargo check; then
    print_success "✅ Code compiles successfully"
else
    print_error "❌ Compilation failed"
fi

# Show final project structure
echo
print_status "Final project structure:"
tree . 2>/dev/null || find . -type f | sort

# Show lib.rs content
echo
print_status "Contents of lib.rs:"
echo "===================="
cat src/lib.rs
echo "===================="

# Show one of the generated files
echo
print_status "Sample generated file (two-sum):"
echo "=================================="
head -30 src/lc_0001_two_sum.rs
echo "=================================="

# Count generated files
SOLUTION_COUNT=$(ls src/lc_*.rs 2>/dev/null | wc -l)
print_success "✅ Generated $SOLUTION_COUNT LeetCode solution files"

# Final instructions
echo
print_highlight "🎉 Test completed successfully!"
print_highlight "📁 Project location: $(pwd)"
print_highlight "📝 You can now inspect the generated files:"
echo "   - Open in your editor: code . (VS Code) or your preferred editor"
echo "   - View files: ls -la src/"
echo "   - Run tests: cargo test"
echo "   - Check compilation: cargo check"
echo "   - View specific file: cat src/lc_0001_two_sum.rs"
echo
print_warning "⚠️  This project will remain for your inspection"
print_warning "   Delete it manually when done: rm -rf $(pwd)"

echo
print_status "Files created:"
ls -la src/