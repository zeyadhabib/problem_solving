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
use std::collections::HashMap;
use std::rc::Rc;

type NodePtr = Option<Rc<RefCell<TreeNode>>>;

impl Solution {
    pub fn find_duplicate_subtrees(root: NodePtr) -> Vec<NodePtr> {
        fn subtree_id(
            root: &NodePtr,
            seen: &mut HashMap<(i32, usize, usize), (usize, usize)>,
            duplicates: &mut Vec<NodePtr>,
        ) -> usize {
            let Some(node) = root else {
                return 0;
            };

            let node = node.borrow();
            let left = subtree_id(&node.left, seen, duplicates);
            let right = subtree_id(&node.right, seen, duplicates);

            let next_id = seen.len() + 1;
            let (id, count) = seen.entry((node.val, left, right)).or_insert((next_id, 0));
            *count += 1;
            if *count == 2 {
                duplicates.push(root.clone());
            }
            *id
        }

        let mut duplicates = Vec::new();
        subtree_id(&root, &mut HashMap::new(), &mut duplicates);
        duplicates
    }
}

#[cfg(test)]
mod tests {
    use super::{Rc, RefCell, Solution, TreeNode};

    #[test]
    fn test_find_duplicate_subtrees() {
        let node = |val, left, right| Some(Rc::new(RefCell::new(TreeNode { val, left, right })));
        let leaf = |val| node(val, None, None);

        {
            let subtree = || node(2, leaf(4), None);
            let root = node(1, subtree(), node(3, subtree(), leaf(4)));
            let result = Solution::find_duplicate_subtrees(root);
            assert_eq!(result.len(), 2);
            assert!(result.contains(&subtree()));
            assert!(result.contains(&leaf(4)));
        }

        {
            let root = node(2, leaf(1), leaf(1));
            assert_eq!(Solution::find_duplicate_subtrees(root), vec![leaf(1)]);
        }

        {
            let subtree = || node(2, leaf(3), None);
            let root = node(2, subtree(), subtree());
            let result = Solution::find_duplicate_subtrees(root);
            assert_eq!(result.len(), 2);
            assert!(result.contains(&subtree()));
            assert!(result.contains(&leaf(3)));
        }

        {
            let mut root = None;
            for _ in 0..5_000 {
                root = node(1, root, None);
            }
            assert!(Solution::find_duplicate_subtrees(root).is_empty());
        }
    }
}
