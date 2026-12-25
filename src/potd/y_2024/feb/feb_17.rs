use crate::Solution;

use std::{cmp::Reverse, collections::BinaryHeap};

impl Solution {
    pub fn furthest_building(heights: Vec<i32>, bricks: i32, ladders: i32) -> i32 {
        let mut bricks = bricks;
        let res =
            heights
                .iter()
                .enumerate()
                .try_fold(BinaryHeap::new(), |mut diffs, (idx, height)| {
                    if let Some(nxt) = heights.get(idx + 1) {
                        let diff = *nxt - *height;
                        if diff > 0 {
                            diffs.push(Reverse(diff));
                        }

                        if diffs.len() as i32 > ladders {
                            bricks -= diffs.pop().unwrap().0;
                        }

                        if bricks < 0 {
                            return Err(idx);
                        }
                    }

                    Ok(diffs)
                });

        match res {
            Ok(_) => heights.len() as i32 - 1,
            Err(ans) => ans as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_furthest_building() {
        {
            let heights = vec![4, 2, 7, 6, 9, 14, 12];
            assert_eq!(Solution::furthest_building(heights, 5, 1), 4);
        }
    }
}
