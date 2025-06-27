# LeetCode Solutions (v2)

A Rust-based CLI tool for solving LeetCode problems with automatic problem setup and testing.

## Features

- 🚀 **Automatic Problem Setup**: Generate problem files directly from LeetCode URLs
- 🦀 **Rust-First**: Native Rust implementation with proper type safety
- 🔄 **Dynamic Code Generation**: Extracts actual function signatures from LeetCode's API
- 🧪 **Built-in Testing**: Integrated test framework with example test cases
- 📝 **Smart Pattern Detection**: Automatically uses Solution struct or standalone functions as appropriate

## Project Structure

```
leetcode_v2/
├── rust/          # Main Rust project with CLI and solutions
│   ├── src/
│   │   ├── cli.rs     # CLI tool for problem management
│   │   ├── lib.rs     # Library module declarations
│   │   └── lc_*.rs    # Individual problem solutions
│   └── Cargo.toml
├── python/        # Python solutions (optional)
└── templates/     # Code templates
```

## Getting Started

### Prerequisites

- Rust (latest stable version)
- Cargo

### Setup

1. Clone the repository and navigate to the leetcode_v2/rust directory
   ```bash
   cd rust
   ```
2. That's it! No build step needed - `cargo run` will handle compilation automatically.

### Usage

#### Creating a New Problem

Generate a new problem file from a LeetCode URL:

```bash
# From the rust directory
cargo run --bin leetcode -- new https://leetcode.com/problems/two-sum/description/
```

This will:
- Fetch problem details from LeetCode's API
- Extract the actual Rust function signature
- Generate a properly formatted `.rs` file in `rust/src/`
- Include any required type definitions (e.g., ListNode, TreeNode)
- Add the module to `rust/src/lib.rs`
- Create placeholder test cases

#### Example Generated File

For the "Add Two Numbers" problem, the CLI generates:

```rust
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}

impl Solution {
    pub fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // TODO: Implement solution
        todo!()
    }
}

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() {
        // TODO: Add test cases from problem examples
    }
}
```

#### Running Tests

Test your solutions:

```bash
# From the rust directory
# Run all tests
cargo test

# Run tests for a specific problem
cargo test lc_0001_two_sum

# Run tests in watch mode (if you have cargo-watch installed)
cargo watch -x test
```

#### Running Solutions

Build and run solutions:

```bash
# From the rust directory
cargo check        # Check for compilation errors
cargo test         # Run tests
```

## CLI Commands

### `new <url>`
Create a new problem from a LeetCode URL.

**Examples:**
```bash
cargo run --bin leetcode -- new https://leetcode.com/problems/two-sum/description/
cargo run --bin leetcode -- new https://leetcode.com/problems/add-two-numbers/description/
cargo run --bin leetcode -- new https://leetcode.com/problems/longest-substring-without-repeating-characters/description/
```

### `debug <url>`
Debug: Print all information found from LeetCode API for troubleshooting.

**Example:**
```bash
cargo run --bin leetcode -- debug https://leetcode.com/problems/longest-common-prefix/description/
```

This command shows:
- Raw API response from LeetCode's GraphQL endpoint
- Extracted problem information (number, title, content)
- Available code snippets for all languages
- Rust code snippet with function signature analysis
- Pattern detection (Solution struct vs standalone function)
- Type definitions extraction
- Parsed examples and test cases

### `run <number> [--rust|--python]`
Run a specific problem solution (legacy command, mainly for Python support).

## Problem Naming Convention

Files are automatically named using the pattern: `lc_{number}_{slug}.rs`

Examples:
- `lc_0001_two_sum.rs`
- `lc_0002_add_two_numbers.rs` 
- `lc_0015_three_sum.rs` (note: "3sum" becomes "three_sum" for valid Rust identifiers)

## Features in Detail

### Smart Function Name Normalization
The CLI automatically handles edge cases:
- Function names starting with numbers (e.g., "3sum" → "three_sum")
- Kebab-case to snake_case conversion
- Reserved keyword avoidance

### Pattern Detection
The CLI automatically detects whether to use:
- **Solution struct pattern**: For most LeetCode problems
- **Standalone function pattern**: For simpler problems or when the API suggests it

### Type Definition Extraction
Automatically extracts and includes required type definitions from LeetCode's code snippets:
- ListNode for linked list problems
- TreeNode for tree problems  
- Custom structs as needed

### Dynamic API Integration
- Uses LeetCode's GraphQL API to fetch real problem data
- Extracts actual function signatures (no hardcoded mappings)
- Pulls example test cases
- Gets problem titles and descriptions

## Troubleshooting

### Common Issues

1. **Compilation Errors**: Make sure you're in the `rust/` directory when running commands

2. **Network Issues**: The CLI requires internet access to fetch problem data from LeetCode

3. **File Already Exists**: The CLI won't overwrite existing files. Delete the existing file first if you want to regenerate it.

4. **Missing Dependencies**: Dependencies are automatically handled by `cargo run`

### Getting Help

```bash
cargo run --bin leetcode -- --help
```

## Development

### Adding New Features

1. CLI logic is in `rust/src/cli.rs`
2. Solution templates are in `templates/`
3. The Rust library structure is in `rust/src/lib.rs`

### Contributing

1. Ensure all code compiles: `cargo check`
2. Run tests: `cargo test`
3. Format code: `cargo fmt`
4. Run clippy: `cargo clippy`

### Quick Start Example

```bash
cd rust
cargo run --bin leetcode -- new https://leetcode.com/problems/reverse-integer/description/
cargo test lc_0007_reverse_integer
```

## License

This project is for educational purposes and personal LeetCode practice.