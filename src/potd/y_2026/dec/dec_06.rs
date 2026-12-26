use crate::Solution;

// Definition for a binary tree node.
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
}

use std::cell::RefCell;
use std::rc::Rc;

type NodePtr = Option<Rc<RefCell<TreeNode>>>;

impl Solution {
    pub fn str2tree_alt(s: String) -> Option<Rc<RefCell<TreeNode>>> {
        fn process_node(s: &[u8], offset: usize) -> (usize, NodePtr) {
            let mut val = 0;

            let mut idx = offset;
            let sign = if s.get(idx) == Some(&b'-') {
                idx += 1;
                -1
            } else {
                1
            };
            let mut children = [None, None];
            let mut child_slots = children.iter_mut();
            while idx < s.len() {
                if s[idx] == b'(' {
                    let slot = child_slots
                        .next()
                        .expect("a node can have at most two children");
                    let (nxt, child) = process_node(s, idx + 1);
                    idx = nxt;
                    *slot = child;
                } else if s[idx] == b')' {
                    break;
                } else {
                    let digit = s[idx];
                    assert!(digit.is_ascii_digit(), "expected a digit in the node value");
                    val = val * 10 + sign * i32::from(digit - b'0');
                    idx += 1;
                }
            }

            let [left, right] = children;
            (
                idx + 1,
                Some(Rc::new(RefCell::new(TreeNode { val, left, right }))),
            )
        }

        if s.is_empty() {
            return None;
        }
        process_node(s.as_bytes(), 0).1
    }

    pub fn str2tree(s: String) -> Option<Rc<RefCell<TreeNode>>> {
        fn process_node(s: &str) -> (&str, NodePtr) {
            if s.is_empty() {
                return (s, None);
            }

            let end = s.find(['(', ')']).unwrap_or(s.len());
            let (value, mut rest) = s.split_at(end);
            let mut node = TreeNode::new(value.parse().expect("invalid node value"));

            for child in [&mut node.left, &mut node.right] {
                let Some(inner) = rest.strip_prefix('(') else {
                    break;
                };
                let (tail, subtree) = process_node(inner);
                *child = subtree;
                rest = tail.strip_prefix(')').expect("expected ')' after child");
            }

            (rest, Some(Rc::new(RefCell::new(node))))
        }

        let (rest, root) = process_node(&s);
        assert!(rest.is_empty(), "unexpected input after tree");
        root
    }
}

#[cfg(test)]
mod tests {
    use super::{NodePtr, Rc, RefCell, Solution, TreeNode};

    #[test]
    fn test_str2tree() {
        run_str2tree_cases(Solution::str2tree);

        {
            for input in ["1(2", "1(2))"] {
                let result = std::panic::catch_unwind(|| Solution::str2tree(input.into()));
                assert!(result.is_err(), "accepted malformed tree: {input}");
            }
        }
    }

    #[test]
    fn test_str2tree_alt() {
        run_str2tree_cases(Solution::str2tree_alt);
    }

    fn run_str2tree_cases(str2tree: fn(String) -> NodePtr) {
        let node = |val, left, right| Some(Rc::new(RefCell::new(TreeNode { val, left, right })));
        let leaf = |val| node(val, None, None);

        {
            assert_eq!(str2tree(String::new()), None);
        }

        {
            assert_eq!(str2tree("4".into()), leaf(4));
        }

        {
            let left = node(2, leaf(3), leaf(1));
            let right = node(6, leaf(5), None);
            assert_eq!(str2tree("4(2(3)(1))(6(5))".into()), node(4, left, right));
        }

        {
            assert_eq!(str2tree("-12".into()), leaf(-12));
        }

        {
            assert_eq!(
                str2tree("4(-2147483648)(2)".into()),
                node(4, leaf(i32::MIN), leaf(2))
            );
        }
    }
}
