// 0014: Longest Common Prefix
// Write a function to find the longest common prefix string amongst an array of strings.
// LeetCode URL: https://leetcode.com/problems/longest-common-prefix/

impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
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
        // Test case 1: Input: strs = ["flower","flow","flight"], Expected: "fl"
        assert_eq!(Solution::longest_common_prefix(vec!["flower".to_string(), "flow".to_string(), "flight".to_string()]), "fl".to_string());
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: strs = ["dog","racecar","car"], Expected: ""
        assert_eq!(Solution::longest_common_prefix(vec!["dog".to_string(), "racecar".to_string(), "car".to_string()]), "".to_string());
    }
}
