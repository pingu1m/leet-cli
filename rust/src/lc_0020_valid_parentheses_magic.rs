// 0020: Valid Parentheses
// Given a string s containing just the characters '(', ')', '{', '}', '[' and ']', determine if the input string is valid.
// LeetCode URL: https://leetcode.com/problems/valid-parentheses/

use crate::solution_utils::LeetCodeSolution;

impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut stack = Vec::new();
        
        for ch in s.chars() {
            match ch {
                '(' | '[' | '{' => stack.push(ch),
                ')' => {
                    if stack.pop() != Some('(') {
                        return false;
                    }
                }
                ']' => {
                    if stack.pop() != Some('[') {
                        return false;
                    }
                }
                '}' => {
                    if stack.pop() != Some('{') {
                        return false;
                    }
                }
                _ => return false,
            }
        }
        
        stack.is_empty()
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
        // Test case 1: Input: s = "()", Expected: true
        let result = Solution::is_valid("()".to_string());
        assert_eq!(result, true);
    }

    #[test]
    fn test_example_2() {
        // Test case 2: Input: s = "()[]{}", Expected: true
        let result = Solution::is_valid("()[]{}".to_string());
        assert_eq!(result, true);
    }

    #[test]
    fn test_example_3() {
        // Test case 3: Input: s = "(]", Expected: false
        let result = Solution::is_valid("(]".to_string());
        assert_eq!(result, false);
    }

    #[test]
    fn test_example_4() {
        // Test case 4: Input: s = "([)]", Expected: false
        let result = Solution::is_valid("([)]".to_string());
        assert_eq!(result, false);
    }

    #[test]
    fn test_example_5() {
        // Test case 5: Input: s = "{[]}", Expected: true
        let result = Solution::is_valid("{[]}".to_string());
        assert_eq!(result, true);
    }

    #[test]
    fn test_with_magic_string_utilities() {
        // Example using the magic string array parsing utilities
        let test_cases = Solution::parse_string_array("[\"()\",\"()[]{}\",\"(]\"]");
        let expected = vec![true, true, false];
        
        for (i, test_case) in test_cases.iter().enumerate() {
            let result = Solution::is_valid(test_case.clone());
            assert_eq!(result, expected[i], "Failed for input: {}", test_case);
        }
    }
}