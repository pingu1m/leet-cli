// 0001: Two Sum
// Given an array of integers nums and an integer target, return indices of the two numbers such that they add up to target.
// LeetCode URL: https://leetcode.com/problems/two-sum/

use crate::solution_utils::LeetCodeSolution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        use std::collections::HashMap;
        let mut map = HashMap::new();
        
        for (i, num) in nums.iter().enumerate() {
            let complement = target - num;
            if let Some(&index) = map.get(&complement) {
                return vec![index as i32, i as i32];
            }
            map.insert(num, i);
        }
        
        vec![]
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
        // Test case 1: Input: nums = [2,7,11,15], target = 9, Expected: [0,1]
        let nums = vec![2, 7, 11, 15];
        let target = 9;
        let result = Solution::two_sum(nums, target);
        assert_eq!(result, vec![0, 1]);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: nums = [3,2,4], target = 6, Expected: [1,2]
        let nums = vec![3, 2, 4];
        let target = 6;
        let result = Solution::two_sum(nums, target);
        assert_eq!(result, vec![1, 2]);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: nums = [3,3], target = 6, Expected: [0,1]
        let nums = vec![3, 3];
        let target = 6;
        let result = Solution::two_sum(nums, target);
        assert_eq!(result, vec![0, 1]);
    }
    
    #[test]
    fn test_with_magic_array_utilities() {
        // Example using the magic array parsing utilities
        let nums: Vec<i32> = Solution::parse_array("[2,7,11,15]");
        let result = Solution::two_sum(nums, 9);
        Solution::assert_array_eq(vec![0, 1], result);
    }
}