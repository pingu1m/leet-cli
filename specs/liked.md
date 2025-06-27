### Option 5: Solution Trait Extension (New Top Recommendation)

**Concept:** Create a comprehensive `SolutionUtils` trait with all test utilities, then have each problem's `Solution` struct implement it. This keeps the implementation clean while providing all utilities.

```rust
// leetcode_v2/rust/src/solution_utils.rs
pub trait SolutionUtils {
    // TreeNode utilities
    fn tree_from_array(input: &str) -> Option<Rc<RefCell<TreeNode>>> {
        TreeNode::from_string(input.to_string())
    }

    fn tree_to_array(root: Option<Rc<RefCell<TreeNode>>>) -> String {
        // Level-order traversal to string with null handling
        TreeNode::to_array(root)
    }

    fn assert_tree_eq(expected: &str, actual: Option<Rc<RefCell<TreeNode>>>) {
        assert_eq!(expected, &Self::tree_to_array(actual),
            "Tree mismatch:\nExpected: {}\nActual:   {}", expected, Self::tree_to_array(actual));
    }

    // ListNode utilities
    fn list_from_array(input: &str) -> Option<Box<ListNode>> {
        ListNode::from_array(input)
    }

    fn list_to_array(head: Option<Box<ListNode>>) -> String {
        ListNode::to_array(head)
    }

    fn assert_list_eq(expected: &str, actual: Option<Box<ListNode>>) {
        assert_eq!(expected, &Self::list_to_array(actual));
    }

    // Graph utilities
    fn graph_from_adjacency_list(input: &str) -> Vec<Vec<i32>> {
        // Parse [[2,4],[1,3],[2,4],[1,3]] format
    }

    // Array utilities with type inference
    fn parse_array<T: FromStr>(input: &str) -> Vec<T>
    where T::Err: std::fmt::Debug {
        // Parse [1,2,3,4] with automatic type inference
    }

    fn parse_2d_array<T: FromStr>(input: &str) -> Vec<Vec<T>>
    where T::Err: std::fmt::Debug {
        // Parse [[1,2],[3,4]] with automatic type inference
    }
}

// Generated problem file - extremely clean!
use crate::solution_utils::SolutionUtils;

impl Solution {
    // ONLY the actual problem solution - no utility clutter!
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        // solution implementation
        todo!()
    }
}

pub struct Solution;

// Auto-implementation of all utilities
impl SolutionUtils for Solution {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() {
        // Test case 1: Input: root = [4,2,7,1,3,6,9], Expected: [4,7,2,9,6,3,1]
        let input = Solution::tree_from_array("[4,2,7,1,3,6,9]");
        let result = Solution::invert_tree(input);
        Solution::assert_tree_eq("[4,7,2,9,6,3,1]", result);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: root = [1,2], Expected: [1,null,2]
        let input = Solution::tree_from_array("[1,2]");
        let result = Solution::invert_tree(input);
        Solution::assert_tree_eq("[1,null,2]", result);
    }
}
```

**Alternative: Even Cleaner with Blanket Implementation**

```rust
// leetcode_v2/rust/src/solution_utils.rs
pub trait SolutionUtils {
    // All utility methods with default implementations
}

// Blanket implementation for ANY struct named Solution
impl<T> SolutionUtils for T where T: Solution {}

// Or even simpler - implement for a marker trait
pub trait LeetCodeSolution {}

impl<T: LeetCodeSolution> SolutionUtils for T {}

// Generated problem file
use crate::solution_utils::{SolutionUtils, LeetCodeSolution};

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

pub struct Solution;
impl LeetCodeSolution for Solution {} // Single line to get all utilities!
```

**Pros:**
- ✅ **Ultra-clean implementation** - `impl Solution` only contains the actual problem solution
- ✅ **All utilities available** - `Solution::tree_from_array()` etc. work seamlessly
- ✅ **Zero boilerplate** - just `impl SolutionUtils for Solution {}` or even `impl LeetCodeSolution for Solution {}`
- ✅ **Centralized utilities** - all test helpers maintained in one place
- ✅ **Type-safe and extensible** - can add new data types easily
- ✅ **Perfect CLI integration** - just needs to add one `use` statement and one `impl` line
- ✅ **Consistent interface** - same utilities available across all problems
- ✅ **Builds on existing code** - leverages your proven `TreeNode::from_string()`

**Cons:**
- ❌ **Requires trait import** - but this is just one line: `use crate::solution_utils::SolutionUtils;`
- ❌ **Additional abstraction layer** - but provides significant benefits

**Implementation Complexity:** Low-Medium
**Maintenance Burden:** Very Low (centralized utilities)
**CLI Integration:** Excellent
