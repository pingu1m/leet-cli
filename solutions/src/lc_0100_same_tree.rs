// 0100: Same Tree
// Given the roots of two binary trees <code>p</code> and <code>q</code>, write a function to check if they are the same or not.
// LeetCode URL: https://leetcode.com/problems/same-tree/

use crate::common::TreeNode;
use crate::solution_utils::LeetCodeSolution;
use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn is_same_tree(p: Option<Rc<RefCell<TreeNode>>>, q: Option<Rc<RefCell<TreeNode>>>) -> bool {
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
        // Test case 1: Input: p = [1,2,3], q = [1,2,3], Expected: true
        let p = Solution::tree_from_array("[1,2,3]");
        let q = Solution::tree_from_array("[1,2,3]");
        let result = Solution::is_same_tree(p, q);
        assert_eq!(result, true);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: p = [1,2], q = [1,null,2], Expected: false
        let p = Solution::tree_from_array("[1,2]");
        let q = Solution::tree_from_array("[1,null,2]");
        let result = Solution::is_same_tree(p, q);
        assert_eq!(result, false);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: p = [1,2,1], q = [1,1,2], Expected: false
        let p = Solution::tree_from_array("[1,2,1]");
        let q = Solution::tree_from_array("[1,1,2]");
        let result = Solution::is_same_tree(p, q);
        assert_eq!(result, false);
    }
}
