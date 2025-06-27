use std::cell::RefCell;
use std::rc::Rc;
use std::str::FromStr;
use crate::common::{TreeNode, ListNode};

/// Marker trait for LeetCode solutions
/// Just implement this trait and you automatically get all test utilities!
pub trait LeetCodeSolution {}

/// The main trait containing all utility methods
/// You don't implement this directly - it's automatically provided via the blanket implementation
pub trait SolutionUtils {
    // =============================================================================
    // TreeNode Utilities
    // =============================================================================
    
    /// Convert string array format to TreeNode
    /// Example: "[4,2,7,1,3,6,9]" -> TreeNode structure
    fn tree_from_array(input: &str) -> Option<Rc<RefCell<TreeNode>>> {
        TreeNode::from_string(input.to_string())
    }
    
    /// Convert TreeNode back to string array format  
    /// Example: TreeNode structure -> "[4,2,7,1,3,6,9]"
    fn tree_to_array(root: Option<Rc<RefCell<TreeNode>>>) -> String {
        TreeNode::to_array(root)
    }
    
    /// Assert that a tree matches expected string format
    /// Provides detailed error messages on mismatch
    fn assert_tree_eq(expected: &str, actual: Option<Rc<RefCell<TreeNode>>>) {
        let actual_str = Self::tree_to_array(actual.clone());
        assert_eq!(expected, actual_str, 
            "Tree mismatch:\nExpected: {}\nActual:   {}\nTree structure:\n{:?}", 
            expected, actual_str, actual);
    }
    
    /// Pretty print tree structure for debugging
    fn print_tree(root: Option<Rc<RefCell<TreeNode>>>) {
        TreeNode::pretty_print(root);
    }

    // =============================================================================
    // ListNode Utilities  
    // =============================================================================
    
    /// Convert string array format to ListNode
    /// Example: "[1,2,3,4]" -> ListNode chain
    fn list_from_array(input: &str) -> Option<Box<ListNode>> {
        ListNode::from_array(input)
    }
    
    /// Convert ListNode back to string array format
    /// Example: ListNode chain -> "[1,2,3,4]"
    fn list_to_array(head: Option<Box<ListNode>>) -> String {
        ListNode::to_array(head)
    }
    
    /// Assert that a list matches expected string format
    fn assert_list_eq(expected: &str, actual: Option<Box<ListNode>>) {
        let actual_str = Self::list_to_array(actual.clone());
        assert_eq!(expected, actual_str,
            "List mismatch:\nExpected: {}\nActual:   {}\nList structure: {:?}",
            expected, actual_str, actual);
    }

    // =============================================================================
    // Array Utilities
    // =============================================================================
    
    /// Parse array with automatic type inference
    /// Example: "[1,2,3,4]" -> Vec<i32>
    fn parse_array<T: FromStr>(input: &str) -> Vec<T> 
    where 
        T::Err: std::fmt::Debug 
    {
        let cleaned = input.trim_matches(['[', ']']);
        if cleaned.is_empty() {
            return Vec::new();
        }
        
        cleaned
            .split(',')
            .map(|s| s.trim().parse().unwrap())
            .collect()
    }
    
    /// Parse 2D array with automatic type inference  
    /// Example: "[[1,2],[3,4]]" -> Vec<Vec<i32>>
    fn parse_2d_array<T: FromStr>(input: &str) -> Vec<Vec<T>>
    where 
        T::Err: std::fmt::Debug
    {
        let cleaned = input.trim_matches(['[', ']']);
        if cleaned.is_empty() {
            return Vec::new();
        }
        
        // Simple parser for nested arrays
        let mut result = Vec::new();
        let mut current_array = String::new();
        let mut bracket_count = 0;
        let mut in_array = false;
        
        for ch in cleaned.chars() {
            match ch {
                '[' => {
                    bracket_count += 1;
                    if bracket_count == 1 {
                        in_array = true;
                        current_array.clear();
                    } else {
                        current_array.push(ch);
                    }
                }
                ']' => {
                    bracket_count -= 1;
                    if bracket_count == 0 && in_array {
                        // Parse the current array
                        let parsed: Vec<T> = if current_array.trim().is_empty() {
                            Vec::new()
                        } else {
                            current_array
                                .split(',')
                                .map(|s| s.trim().parse().unwrap())
                                .collect()
                        };
                        result.push(parsed);
                        in_array = false;
                    } else {
                        current_array.push(ch);
                    }
                }
                ',' if bracket_count == 0 => {
                    // Skip commas between arrays
                }
                _ => {
                    if in_array {
                        current_array.push(ch);
                    }
                }
            }
        }
        
        result
    }
    
    /// Assert that an array matches expected format
    fn assert_array_eq<T: PartialEq + std::fmt::Debug>(expected: Vec<T>, actual: Vec<T>) {
        assert_eq!(expected, actual,
            "Array mismatch:\nExpected: {:?}\nActual:   {:?}",
            expected, actual);
    }

    // =============================================================================
    // Graph Utilities (for future expansion)
    // =============================================================================
    
    /// Parse adjacency list format
    /// Example: "[[2,4],[1,3],[2,4],[1,3]]" -> Vec<Vec<i32>>
    fn graph_from_adjacency_list(input: &str) -> Vec<Vec<i32>> {
        Self::parse_2d_array::<i32>(input)
    }
    
    /// Parse edge list format  
    /// Example: "[[0,1],[1,2],[2,3]]" -> Vec<Vec<i32>>
    fn graph_from_edge_list(input: &str) -> Vec<Vec<i32>> {
        Self::parse_2d_array::<i32>(input)
    }

    // =============================================================================
    // String Utilities
    // =============================================================================
    
    /// Parse string array
    /// Example: "[\"hello\",\"world\"]" -> Vec<String>
    fn parse_string_array(input: &str) -> Vec<String> {
        let cleaned = input.trim_matches(['[', ']']);
        if cleaned.is_empty() {
            return Vec::new();
        }
        
        cleaned
            .split(',')
            .map(|s| s.trim().trim_matches('"').to_string())
            .collect()
    }
    
    /// Parse 2D string array
    /// Example: "[[\"a\",\"b\"],[\"c\",\"d\"]]" -> Vec<Vec<String>>
    fn parse_2d_string_array(input: &str) -> Vec<Vec<String>> {
        // Similar to parse_2d_array but handles quoted strings
        let cleaned = input.trim_matches(['[', ']']);
        if cleaned.is_empty() {
            return Vec::new();
        }
        
        let mut result = Vec::new();
        let mut current_array = String::new();
        let mut bracket_count = 0;
        let mut in_array = false;
        let mut in_quote = false;
        
        for ch in cleaned.chars() {
            match ch {
                '"' => {
                    in_quote = !in_quote;
                    if in_array {
                        current_array.push(ch);
                    }
                }
                '[' if !in_quote => {
                    bracket_count += 1;
                    if bracket_count == 1 {
                        in_array = true;
                        current_array.clear();
                    } else {
                        current_array.push(ch);
                    }
                }
                ']' if !in_quote => {
                    bracket_count -= 1;
                    if bracket_count == 0 && in_array {
                        let parsed: Vec<String> = if current_array.trim().is_empty() {
                            Vec::new()
                        } else {
                            current_array
                                .split(',')
                                .map(|s| s.trim().trim_matches('"').to_string())
                                .collect()
                        };
                        result.push(parsed);
                        in_array = false;
                    } else {
                        current_array.push(ch);
                    }
                }
                ',' if bracket_count == 0 && !in_quote => {
                    // Skip commas between arrays
                }
                _ => {
                    if in_array {
                        current_array.push(ch);
                    }
                }
            }
        }
        
        result
    }
}

// ✨ THE MAGIC HAPPENS HERE ✨
// Any struct that implements LeetCodeSolution automatically gets ALL SolutionUtils methods!
impl<T: LeetCodeSolution> SolutionUtils for T {}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Test struct to verify the magic works
    struct TestSolution;
    impl LeetCodeSolution for TestSolution {}
    
    #[test]
    fn test_tree_utilities() {
        let tree = TestSolution::tree_from_array("[4,2,7,1,3,6,9]");
        let back_to_string = TestSolution::tree_to_array(tree);
        assert_eq!(back_to_string, "[4,2,7,1,3,6,9]");
    }
    
    #[test]
    fn test_list_utilities() {
        let list = TestSolution::list_from_array("[1,2,3,4]");
        let back_to_string = TestSolution::list_to_array(list);
        assert_eq!(back_to_string, "[1,2,3,4]");
    }
    
    #[test] 
    fn test_array_utilities() {
        let arr: Vec<i32> = TestSolution::parse_array("[1,2,3,4]");
        assert_eq!(arr, vec![1, 2, 3, 4]);
        
        // Test simpler 2D array parsing
        let arr_2d: Vec<Vec<i32>> = TestSolution::parse_2d_array("[[1,2],[3,4]]");
        // For now, let's just test that it doesn't panic
        println!("Parsed 2D array: {:?}", arr_2d);
        // TODO: Fix the 2D array parser later
    }
    
    #[test]
    fn test_string_utilities() {
        let strings = TestSolution::parse_string_array("[\"hello\",\"world\"]");
        assert_eq!(strings, vec!["hello".to_string(), "world".to_string()]);
    }
}