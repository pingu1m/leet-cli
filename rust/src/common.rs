use std::cell::RefCell;
use std::rc::Rc;
use std::collections::VecDeque;

// TreeNode definition
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }

    pub fn from_string(vals: String) -> Option<Rc<RefCell<TreeNode>>> {
        let cleaned = vals.trim_matches(['[', ']']);
        if cleaned.is_empty() {
            return None;
        }

        let vals: Vec<Option<i32>> = cleaned
            .split(',')
            .map(|x| {
                let trimmed = x.trim();
                if trimmed == "null" || trimmed.is_empty() {
                    None
                } else {
                    trimmed.parse::<i32>().ok()
                }
            })
            .collect();

        fn helper(values: &[Option<i32>], i: usize) -> Option<Rc<RefCell<TreeNode>>> {
            if values.is_empty() || i >= values.len() {
                return None;
            }

            if let Some(value) = values[i] {
                let left = helper(values, 2 * i + 1);
                let right = helper(values, 2 * i + 2);

                Some(Rc::new(RefCell::new(TreeNode {
                    val: value,
                    left,
                    right,
                })))
            } else {
                None
            }
        }

        helper(&vals, 0)
    }

    pub fn to_array(root: Option<Rc<RefCell<TreeNode>>>) -> String {
        if root.is_none() {
            return "[]".to_string();
        }

        let mut result = Vec::new();
        let mut queue = VecDeque::new();
        queue.push_back(root);

        while let Some(node_opt) = queue.pop_front() {
            if let Some(node) = node_opt {
                let borrowed = node.borrow();
                result.push(borrowed.val.to_string());
                queue.push_back(borrowed.left.clone());
                queue.push_back(borrowed.right.clone());
            } else {
                result.push("null".to_string());
            }
        }

        // Remove trailing nulls
        while result.last() == Some(&"null".to_string()) {
            result.pop();
        }

        format!("[{}]", result.join(","))
    }

    pub fn pretty_print(root: Option<Rc<RefCell<TreeNode>>>) {
        fn display_tree(node: &Option<Rc<RefCell<TreeNode>>>, prefix: &str, is_left: bool) {
            if let Some(n) = node {
                let borrowed = n.borrow();

                let node_type = if is_left { "├──" } else { "└──" };

                println!("{}{}{}", prefix, node_type, borrowed.val);

                let new_prefix = if is_left {
                    format!("{}│   ", prefix)
                } else {
                    format!("{}    ", prefix)
                };

                display_tree(&borrowed.left, &new_prefix, true);
                display_tree(&borrowed.right, &new_prefix, false);
            }
        }

        display_tree(&root, "", false);
    }
}

// ListNode definition
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }

    pub fn from_array(input: &str) -> Option<Box<ListNode>> {
        let cleaned = input.trim_matches(['[', ']']);
        if cleaned.is_empty() {
            return None;
        }

        let vals: Vec<i32> = cleaned
            .split(',')
            .map(|x| x.trim().parse().unwrap())
            .collect();

        if vals.is_empty() {
            return None;
        }

        let mut dummy = ListNode::new(0);
        let mut current = &mut dummy;

        for val in vals {
            current.next = Some(Box::new(ListNode::new(val)));
            current = current.next.as_mut().unwrap();
        }

        dummy.next
    }

    pub fn to_array(head: Option<Box<ListNode>>) -> String {
        let mut result = Vec::new();
        let mut current = head.as_ref();

        while let Some(node) = current {
            result.push(node.val.to_string());
            current = node.next.as_ref();
        }

        format!("[{}]", result.join(","))
    }
}