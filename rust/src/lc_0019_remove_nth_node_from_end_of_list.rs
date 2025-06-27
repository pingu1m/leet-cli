// 0019: Remove Nth Node From End of List
// Given the <code>head</code> of a linked list, remove the <code>n<sup>th</sup></code> node from the end of the list and return its head.
// LeetCode URL: https://leetcode.com/problems/remove-nth-node-from-end-of-list/

use crate::common::ListNode;
use crate::solution_utils::LeetCodeSolution;

impl Solution {
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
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
        // Test case 1: Input: head = [1,2,3,4,5], n = 2, Expected: [1,2,3,5]
        let head = Solution::list_from_array("[1,2,3,4,5]");
        let n = 2;
        let result = Solution::remove_nth_from_end(head, n);
        Solution::assert_list_eq("[1,2,3,5]", result);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: head = [1], n = 1, Expected: []
        let head = Solution::list_from_array("[1]");
        let n = 1;
        let result = Solution::remove_nth_from_end(head, n);
        Solution::assert_list_eq("[]", result);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: head = [1,2], n = 1, Expected: [1]
        let head = Solution::list_from_array("[1,2]");
        let n = 1;
        let result = Solution::remove_nth_from_end(head, n);
        Solution::assert_list_eq("[1]", result);
    }
}
