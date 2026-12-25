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

use crate::Solution;

use std::cell::RefCell;
use std::rc::Rc;

type TreeNodePtr = Option<Rc<RefCell<TreeNode>>>;

impl Solution {
    pub fn split_bst(root: TreeNodePtr, target: i32) -> Vec<TreeNodePtr> {
        let Some(root) = root else {
            return vec![None, None];
        };

        let mut node = root.borrow_mut();
        let (child, root_side) = if node.val <= target {
            (&mut node.right, 0)
        } else {
            (&mut node.left, 1)
        };

        let mut parts = Self::split_bst(child.take(), target);
        *child = parts[root_side].replace(Rc::clone(&root));
        parts
    }
}

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut freq = [0; 26];
        let k = k as usize;
        if k >= freq.len() {
            return 0;
        }

        for byte in s.bytes() {
            freq[usize::from(byte - b'a')] += 1;
        }

        freq.select_nth_unstable_by(k, |a, b| b.cmp(a));
        freq[k..].iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::{Rc, RefCell, Solution, TreeNode};

    #[test]
    fn test_split_bst() {
        let node = |val, left, right| Some(Rc::new(RefCell::new(TreeNode { val, left, right })));
        let leaf = |val| node(val, None, None);
        let small_tree = || node(2, leaf(1), leaf(3));

        {
            assert_eq!(Solution::split_bst(None, 2), vec![None, None]);
        }

        {
            assert_eq!(
                Solution::split_bst(small_tree(), 0),
                vec![None, small_tree()]
            );
        }

        {
            assert_eq!(
                Solution::split_bst(small_tree(), 3),
                vec![small_tree(), None]
            );
        }

        {
            let left = node(2, leaf(1), node(4, leaf(3), None));
            let root = node(5, left, leaf(6));
            assert_eq!(
                Solution::split_bst(root, 3),
                vec![small_tree(), node(5, leaf(4), leaf(6))]
            );
        }
    }

    #[test]
    fn test_min_deletion() {
        let alphabet = "abcdefghijklmnopqrstuvwxyz";

        {
            assert_eq!(Solution::min_deletion("abzzz".into(), 1), 2);
        }

        {
            assert_eq!(Solution::min_deletion("aaabbccd".into(), 2), 3);
        }

        {
            assert_eq!(Solution::min_deletion("aabb".into(), 3), 0);
        }

        {
            assert_eq!(Solution::min_deletion("aabc".into(), 0), 4);
        }

        {
            assert_eq!(Solution::min_deletion(alphabet.into(), 25), 1);
        }

        {
            assert_eq!(Solution::min_deletion(alphabet.into(), 26), 0);
        }
    }
}
