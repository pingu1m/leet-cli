# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust-based CLI tool for solving LeetCode problems with automatic problem setup and testing. The CLI tool generates LeetCode solution files directly in your Rust project's `src/` directory.

The project supports:
- **CLI tool** - Located in `cli/` directory, binary named `leet`
- **Solution generation** - Creates files in any Rust project with a Cargo.toml
- **Python support** - Optional Python solution generation

## Key Commands

### Using the CLI (from any Rust project root)
```bash
# First, ensure you're in a directory with Cargo.toml
# The CLI will check for this and show an error if not found

# Create new problem from LeetCode URL (generates in ./src/)
leet new https://leetcode.com/problems/two-sum/description/

# Debug API response for troubleshooting  
leet debug https://leetcode.com/problems/two-sum/description/

# Legacy run command for templates
leet run 001 --rust
```

### Development Commands (from your Rust project root)
```bash
# Run all tests
cargo test

# Run tests for specific problem
cargo test lc_0001_two_sum

# Check compilation without running
cargo check

# Format code
cargo fmt

# Run linter
cargo clippy
```

### Installing the CLI
```bash
# From the cli/ directory
cd cli && cargo install --path .
# Now 'leet' command is available globally
```

### Python Commands (from python/ directory)
```bash
# Run tests
pytest

# Run tests in watch mode
pytest-watcher

# Run specific test file
pytest lc_0001_two_sum.py
```

## Architecture

### Core Components
- **`cli.rs`**: Main CLI application with clap-based command parsing
- **`lib.rs`**: Module declarations and library structure
- **`common.rs`**: Shared data structures (TreeNode, ListNode) with parsing utilities
- **`solution_utils.rs`**: Magic trait system providing test utilities via `LeetCodeSolution` marker trait

### Problem File Structure
Problems follow naming convention: `lc_{number}_{slug}.rs`
- Regular solutions: `lc_0001_two_sum.rs`
- Magic examples: `lc_0001_two_sum_magic.rs` (showcase utility features)

### Magic Solution System
The project includes a sophisticated utility system:
- Implement `LeetCodeSolution` marker trait to automatically get all test utilities
- Provides `SolutionUtils` trait with methods for arrays, trees, and linked lists
- Includes parsing (`tree_from_array`, `list_from_array`) and assertion utilities (`assert_tree_eq`, `assert_list_eq`)

### Problem Generation Flow
1. CLI fetches problem data from LeetCode's GraphQL API
2. Extracts Rust function signatures and required type definitions
3. Generates properly formatted `.rs` files with placeholder implementations
4. Automatically adds module declarations to `lib.rs`
5. Creates test stubs based on problem examples

### Directory Structure
```
cli/src/
└── main.rs            # CLI tool entry point (binary: leet)

templates/
├── rust/leetcode.rs.template
└── python/solution.py.template

# In your Rust project (where you run the CLI):
src/
├── lib.rs             # Created automatically if missing
├── common.rs          # Auto-created: Shared data structures (TreeNode, ListNode)
├── solution_utils.rs  # Auto-created: Test utility traits and magic system
└── lc_*.rs           # Generated LeetCode solutions
```

## Development Notes

### Working Directory
- The CLI must be run from a Rust project root (directory containing Cargo.toml)
- Generated files are placed in `./src/` relative to the current directory
- If `lib.rs` doesn't exist, it will be created automatically with basic structure

### Problem Creation
The CLI automatically handles:
- **Utility file creation**: Automatically creates `common.rs` and `solution_utils.rs` if they don't exist
- Function name normalization (e.g., "3sum" → "three_sum")
- Pattern detection (Solution struct vs standalone functions)
- Type definition extraction from LeetCode snippets
- Module registration in lib.rs (including utility modules)

### Testing Approach
- Each problem file includes its own `#[cfg(test)]` module
- Tests use either standard assertions or the magic utility system
- Magic system provides enhanced debugging with detailed error messages