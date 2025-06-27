// 0226: Invert Binary Tree
// Given the <code>root</code> of a binary tree, invert the tree, and return <em>its root</em>.
// LeetCode URL: https://leetcode.com/problems/invert-binary-tree/

use crate::common::TreeNode;
use crate::solution_utils::LeetCodeSolution;
use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        // TODO: Implement solution
        todo!()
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
        // Test case 1: Input: root = [4,2,7,1,3,6,9], Expected: [4,7,2,9,6,3,1]
        let root = Solution::tree_from_array("[4,2,7,1,3,6,9]");
        let result = Solution::invert_tree(root);
        Solution::assert_tree_eq("[4,7,2,9,6,3,1]", result);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: root = [2,1,3], Expected: [2,3,1]
        let root = Solution::tree_from_array("[2,1,3]");
        let result = Solution::invert_tree(root);
        Solution::assert_tree_eq("[2,3,1]", result);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: root = [], Expected: []
        let root = Solution::tree_from_array("[]");
        let result = Solution::invert_tree(root);
        Solution::assert_tree_eq("[]", result);
    }
}
