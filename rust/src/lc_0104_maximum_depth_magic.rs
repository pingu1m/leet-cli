// 0104: Maximum Depth of Binary Tree
// Given the root of a binary tree, return its maximum depth.
// LeetCode URL: https://leetcode.com/problems/maximum-depth-of-binary-tree/

use crate::solution_utils::LeetCodeSolution;
use crate::common::TreeNode;
use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        match root {
            Some(node) => {
                let borrowed = node.borrow();
                let left_depth = Solution::max_depth(borrowed.left.clone());
                let right_depth = Solution::max_depth(borrowed.right.clone());
                1 + left_depth.max(right_depth)
            }
            None => 0,
        }
    }
}

pub struct Solution;

// ✨ THE MAGIC LINE ✨ - This gives us ALL test utilities!
impl LeetCodeSolution for Solution {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution_utils::SolutionUtils;

    #[test]
    fn test_example_1() {
        // Test case 1: Input: root = [3,9,20,null,null,15,7], Expected: 3
        let root = Solution::tree_from_array("[3,9,20,null,null,15,7]");
        let result = Solution::max_depth(root);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: root = [1,null,2], Expected: 2
        let root = Solution::tree_from_array("[1,null,2]");
        let result = Solution::max_depth(root);
        assert_eq!(result, 2);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: root = [], Expected: 0
        let root = Solution::tree_from_array("[]");
        let result = Solution::max_depth(root);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_single_node() {
        // Test case 4: Input: root = [1], Expected: 1
        let root = Solution::tree_from_array("[1]");
        let result = Solution::max_depth(root);
        assert_eq!(result, 1);
    }

    #[test]
    fn test_with_debug_printing() {
        // Example showing debug utilities
        let root = Solution::tree_from_array("[3,9,20,null,null,15,7]");
        println!("Tree structure:");
        Solution::print_tree(root.clone());
        println!("Tree as array: {}", Solution::tree_to_array(root.clone()));
        
        let result = Solution::max_depth(root);
        assert_eq!(result, 3);
    }
}