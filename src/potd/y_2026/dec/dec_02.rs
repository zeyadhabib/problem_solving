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
type TreeNodePtr = Option<Rc<RefCell<TreeNode>>>;

impl Solution {
    pub fn find_distance(root: TreeNodePtr, p: i32, q: i32) -> i32 {
        const MISSING: i32 = i32::MAX;

        fn distances(node: &TreeNodePtr, p: i32, q: i32) -> (i32, i32) {
            let Some(node) = node else {
                return (MISSING, MISSING);
            };
            let node = node.borrow();
            let mut to_p = if node.val == p { 0 } else { MISSING };
            let mut to_q = if node.val == q { 0 } else { MISSING };

            for child in [&node.left, &node.right] {
                let (child_p, child_q) = distances(child, p, q);
                if child_p != MISSING && child_q != MISSING {
                    // Both distances are already measured from the lowest common ancestor.
                    return (child_p, child_q);
                }
                to_p = to_p.min(child_p.saturating_add(1));
                to_q = to_q.min(child_q.saturating_add(1));
            }
            (to_p, to_q)
        }

        match distances(&root, p, q) {
            (MISSING, _) | (_, MISSING) => 0,
            (to_p, to_q) => to_p + to_q,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Rc, RefCell, Solution, TreeNode};

    #[test]
    fn test_find_distance() {
        {
            let node =
                |val, left, right| Some(Rc::new(RefCell::new(TreeNode { val, left, right })));
            let leaf = |val| node(val, None, None);
            let root = node(1, node(2, leaf(4), leaf(5)), leaf(3));
            assert_eq!(Solution::find_distance(root, 4, 3), 3);
        }
    }
}
