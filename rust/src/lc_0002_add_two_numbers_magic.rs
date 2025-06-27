// 0002: Add Two Numbers
// You are given two non-empty linked lists representing two non-negative integers.
// LeetCode URL: https://leetcode.com/problems/add-two-numbers/

use crate::solution_utils::LeetCodeSolution;
use crate::common::ListNode;

impl Solution {
    pub fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy_head = ListNode::new(0);
        let mut current = &mut dummy_head;
        let mut carry = 0;
        let mut p = l1.as_ref();
        let mut q = l2.as_ref();
        
        while p.is_some() || q.is_some() || carry != 0 {
            let x = p.map_or(0, |node| node.val);
            let y = q.map_or(0, |node| node.val);
            let sum = carry + x + y;
            
            carry = sum / 10;
            current.next = Some(Box::new(ListNode::new(sum % 10)));
            current = current.next.as_mut().unwrap();
            
            if let Some(node) = p {
                p = node.next.as_ref();
            }
            if let Some(node) = q {
                q = node.next.as_ref();
            }
        }
        
        dummy_head.next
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
        // Test case 1: Input: l1 = [2,4,3], l2 = [5,6,4], Expected: [7,0,8]
        let l1 = Solution::list_from_array("[2,4,3]");
        let l2 = Solution::list_from_array("[5,6,4]");
        let result = Solution::add_two_numbers(l1, l2);
        Solution::assert_list_eq("[7,0,8]", result);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: l1 = [0], l2 = [0], Expected: [0]
        let l1 = Solution::list_from_array("[0]");
        let l2 = Solution::list_from_array("[0]");
        let result = Solution::add_two_numbers(l1, l2);
        Solution::assert_list_eq("[0]", result);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: l1 = [9,9,9,9,9,9,9], l2 = [9,9,9,9], Expected: [8,9,9,9,0,0,0,1]
        let l1 = Solution::list_from_array("[9,9,9,9,9,9,9]");
        let l2 = Solution::list_from_array("[9,9,9,9]");
        let result = Solution::add_two_numbers(l1, l2);
        Solution::assert_list_eq("[8,9,9,9,0,0,0,1]", result);
    }
}