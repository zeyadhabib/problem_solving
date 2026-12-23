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
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

type NodePtr = Option<Rc<RefCell<TreeNode>>>;

impl Solution {
    pub fn find_closest_leaf(root: NodePtr, k: i32) -> i32 {
        fn build_parents(
            node: &NodePtr,
            parent: &NodePtr,
            k: i32,
            parents: &mut HashMap<i32, NodePtr>,
            start: &mut NodePtr,
        ) {
            let Some(current) = node else {
                return;
            };
            let current = current.borrow();

            if current.val == k {
                *start = node.clone();
            }

            parents.insert(current.val, parent.clone());
            for child in [&current.left, &current.right] {
                build_parents(child, node, k, parents, start);
            }
        }

        let mut parents = HashMap::new();
        let mut start = None;
        build_parents(&root, &None, k, &mut parents, &mut start);

        let mut visited = HashSet::from([k]);
        let mut queue = VecDeque::from_iter(start);

        while let Some(node) = queue.pop_front() {
            let node = node.borrow();
            if node.left.is_none() && node.right.is_none() {
                return node.val;
            }

            let parent = parents.get(&node.val).and_then(Option::as_ref);
            let neighbors = [parent, node.left.as_ref(), node.right.as_ref()];
            for neighbor in neighbors.into_iter().flatten() {
                if visited.insert(neighbor.borrow().val) {
                    queue.push_back(Rc::clone(neighbor));
                }
            }
        }

        0
    }
}

#[cfg(test)]
mod tests {
    use super::{Rc, RefCell, Solution, TreeNode};

    #[test]
    fn test_find_closest_leaf() {
        let node = |val, left, right| Some(Rc::new(RefCell::new(TreeNode { val, left, right })));
        let leaf = |val| node(val, None, None);

        {
            let root = node(1, leaf(3), leaf(2));
            let result = Solution::find_closest_leaf(root, 1);
            assert!(matches!(result, 2 | 3), "expected 2 or 3, got {result}");
        }

        {
            let root = leaf(1);
            assert_eq!(Solution::find_closest_leaf(root, 1), 1);
        }

        {
            let left = node(2, node(4, node(5, leaf(6), None), None), None);
            let root = node(1, left, leaf(3));
            assert_eq!(Solution::find_closest_leaf(root, 2), 3);
        }
    }
}
