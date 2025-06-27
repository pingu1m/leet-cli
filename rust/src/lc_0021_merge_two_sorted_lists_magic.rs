// 0021: Merge Two Sorted Lists
// You are given the heads of two sorted linked lists list1 and list2. Merge the two lists into one sorted list.
// LeetCode URL: https://leetcode.com/problems/merge-two-sorted-lists/

use crate::solution_utils::LeetCodeSolution;
use crate::common::ListNode;

impl Solution {
    pub fn merge_two_lists(list1: Option<Box<ListNode>>, list2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        match (list1, list2) {
            (None, None) => None,
            (Some(list), None) | (None, Some(list)) => Some(list),
            (Some(mut l1), Some(mut l2)) => {
                if l1.val <= l2.val {
                    l1.next = Solution::merge_two_lists(l1.next.take(), Some(l2));
                    Some(l1)
                } else {
                    l2.next = Solution::merge_two_lists(Some(l1), l2.next.take());
                    Some(l2)
                }
            }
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
        // Test case 1: Input: list1 = [1,2,4], list2 = [1,3,4], Expected: [1,1,2,3,4,4]
        let list1 = Solution::list_from_array("[1,2,4]");
        let list2 = Solution::list_from_array("[1,3,4]");
        let result = Solution::merge_two_lists(list1, list2);
        Solution::assert_list_eq("[1,1,2,3,4,4]", result);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: list1 = [], list2 = [], Expected: []
        let list1 = Solution::list_from_array("[]");
        let list2 = Solution::list_from_array("[]");
        let result = Solution::merge_two_lists(list1, list2);
        Solution::assert_list_eq("[]", result);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: list1 = [], list2 = [0], Expected: [0]
        let list1 = Solution::list_from_array("[]");
        let list2 = Solution::list_from_array("[0]");
        let result = Solution::merge_two_lists(list1, list2);
        Solution::assert_list_eq("[0]", result);
    }

    #[test]
    fn test_different_lengths() {
        // Test case 4: Input: list1 = [1,2,3,4,5], list2 = [6], Expected: [1,2,3,4,5,6]
        let list1 = Solution::list_from_array("[1,2,3,4,5]");
        let list2 = Solution::list_from_array("[6]");
        let result = Solution::merge_two_lists(list1, list2);
        Solution::assert_list_eq("[1,2,3,4,5,6]", result);
    }

    #[test]
    fn test_magic_utilities_showcase() {
        // Showcase various magic utilities working together
        let list1 = Solution::list_from_array("[1,3,5]");
        let list2 = Solution::list_from_array("[2,4,6]");
        
        println!("List 1: {}", Solution::list_to_array(list1.clone()));
        println!("List 2: {}", Solution::list_to_array(list2.clone()));
        
        let result = Solution::merge_two_lists(list1, list2);
        
        println!("Merged: {}", Solution::list_to_array(result.clone()));
        Solution::assert_list_eq("[1,2,3,4,5,6]", result);
    }
}