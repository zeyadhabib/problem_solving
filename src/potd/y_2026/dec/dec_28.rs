use crate::Solution;

use std::{cell::RefCell, rc::Rc};

type STreeNodePtr = Option<Rc<RefCell<SegTreeNode>>>;

struct SegTreeNode {
    val: i32,
    start: isize,
    end: isize,
    left: STreeNodePtr,
    right: STreeNodePtr,
}

impl SegTreeNode {
    pub fn new(
        val: i32,
        start: isize,
        end: isize,
        left: STreeNodePtr,
        right: STreeNodePtr,
    ) -> Self {
        Self {
            val,
            start,
            end,
            left,
            right,
        }
    }

    pub fn build(vals: &Vec<i32>) -> STreeNodePtr {
        fn build(vals: &Vec<i32>, start: isize, end: isize) -> STreeNodePtr {
            if start > end {
                return None;
            }

            if start == end {
                return Some(Rc::new(RefCell::new(SegTreeNode::new(
                    vals[start as usize],
                    start,
                    end,
                    None,
                    None,
                ))));
            }

            let mid = start + (end - start) / 2;
            let left_ptr = build(vals, start, mid);
            let right_ptr = build(vals, mid + 1, end);

            let left_val = left_ptr.as_ref().map_or(0, |node| node.borrow().val);
            let right_val = right_ptr.as_ref().map_or(0, |node| node.borrow().val);
            Some(Rc::new(RefCell::new(SegTreeNode::new(
                left_val + right_val,
                start,
                end,
                left_ptr,
                right_ptr,
            ))))
        }

        build(vals, 0, vals.len().checked_sub(1)? as isize)
    }

    /// Sums `left..=right` using the original array indices, even on a subtree.
    pub fn query(&self, left: isize, right: isize) -> i32 {
        if left > right || right < self.start || left > self.end {
            return 0;
        }
        if left <= self.start && self.end <= right {
            return self.val;
        }

        let mut sum = 0;
        if let Some(left_child) = &self.left {
            sum += left_child.borrow().query(left, right);
        }
        if let Some(right_child) = &self.right {
            sum += right_child.borrow().query(left, right);
        }
        sum
    }

    pub fn update(&mut self, idx: isize, val: i32) {
        if idx == self.start && idx == self.end {
            self.val = val;
            return;
        }

        if idx < self.start || idx > self.end {
            return;
        }

        let mut left_val = 0;
        if let Some(left) = &self.left {
            let mut left = left.borrow_mut();
            if idx <= left.end {
                left.update(idx, val);
            }

            left_val = left.val;
        }

        let mut right_val = 0;
        if let Some(right) = &self.right {
            let mut right = right.borrow_mut();
            if idx >= right.start {
                right.update(idx, val);
            }

            right_val = right.val
        }

        self.val = left_val + right_val;
    }
}

struct NumArray {
    root: STreeNodePtr,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Only the judge and tests call NumArray")
)]
impl NumArray {
    fn new(nums: Vec<i32>) -> Self {
        Self {
            root: SegTreeNode::build(&nums),
        }
    }

    fn update(&self, index: i32, val: i32) {
        if let Some(root) = &self.root {
            root.borrow_mut().update(index as isize, val);
        }
    }

    fn sum_range(&self, left: i32, right: i32) -> i32 {
        if let Some(root) = &self.root {
            root.borrow().query(left as isize, right as isize)
        } else {
            0
        }
    }
}

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0; n + 1];

        for (idx, &light) in lights.iter().enumerate() {
            if light == 0 {
                continue;
            }

            let radius = light as isize;
            let start = idx.saturating_sub_signed(radius);
            let end_exclusive = idx.saturating_add_signed(radius + 1).min(n);
            diff[start] += 1;
            diff[end_exclusive] -= 1;
        }

        for idx in 1..diff.len() {
            diff[idx] += diff[idx - 1];
        }

        diff[..n]
            .split(|&coverage| coverage > 0)
            .map(|gap| gap.len().div_ceil(3) as i32)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::{NumArray, SegTreeNode, Solution};

    #[test]
    fn test_build() {
        {
            assert!(SegTreeNode::build(&vec![]).is_none());
        }
    }

    #[test]
    fn test_query() {
        let vals = vec![2, -3, 5, 7, 1];
        let root = SegTreeNode::build(&vals).unwrap();
        let tree = root.borrow();

        {
            for left in 0..vals.len() {
                for right in left..vals.len() {
                    assert_eq!(
                        tree.query(left as isize, right as isize),
                        vals[left..=right].iter().sum::<i32>()
                    );
                }
            }
        }

        {
            let right = tree.right.as_ref().unwrap().borrow();
            assert_eq!(right.query(2, 3), 7);
        }

        {
            assert_eq!(tree.query(-2, 1), -1);
        }

        {
            assert_eq!(tree.query(5, 7), 0);
        }

        {
            assert_eq!(tree.query(3, 2), 0);
        }
    }

    #[test]
    fn test_update() {
        {
            let nums = NumArray::new(vec![1, 3, 5]);
            assert_eq!(nums.sum_range(0, 2), 9);
            nums.update(1, 2);
            assert_eq!(nums.sum_range(0, 1), 3);
            assert_eq!(nums.sum_range(0, 2), 8);
        }

        {
            let nums = NumArray::new(vec![2, -3, 5, 7, 1]);
            nums.update(4, -2);
            assert_eq!(nums.sum_range(3, 4), 5);
            nums.update(4, 0);
            assert_eq!(nums.sum_range(0, 4), 11);
        }
    }

    #[test]
    fn test_sum_range() {
        {
            let nums = NumArray::new(vec![-2, 0, 3, -5, 2, -1]);
            assert_eq!(nums.sum_range(2, 5), -1);
        }

        {
            let nums = NumArray::new(vec![7]);
            assert_eq!(nums.sum_range(0, 0), 7);
        }

        {
            let nums = NumArray::new(vec![]);
            assert_eq!(nums.sum_range(0, 0), 0);
        }
    }

    #[test]
    fn test_min_lights() {
        {
            let lights: Vec<i32> = vec![0, 0, 0, 0];
            assert_eq!(Solution::min_lights(lights), 2);
        }

        {
            let lights: Vec<i32> = vec![0, 0, 0, 2, 0];
            assert_eq!(Solution::min_lights(lights), 1);
        }

        {
            let lights: Vec<i32> = vec![0, 0, 0];
            assert_eq!(Solution::min_lights(lights), 1);
        }

        {
            let lights: Vec<i32> = vec![0, 0, 1, 0, 0];
            assert_eq!(Solution::min_lights(lights), 2);
        }
    }
}
