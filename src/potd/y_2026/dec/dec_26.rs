use crate::Solution;

use std::collections::BTreeSet;

impl Solution {
    /// Panics if a bulb ID is outside `0..128`.
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on = 0_u128;
        for bulb in bulbs {
            on ^= 1_u128
                .checked_shl(bulb as u32)
                .expect("bulb ID must fit in the bitset");
        }

        let mut result = Vec::with_capacity(on.count_ones() as usize);
        for bulb in 0..u128::BITS {
            let shifted = on
                .checked_shr(bulb)
                .expect("bulb ID must fit in the bitset");
            if shifted & 1 != 0 {
                result.push(bulb as i32);
            }
        }
        result
    }

    pub fn toggle_light_bulbs_alt(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on = BTreeSet::new();
        for bulb in bulbs {
            if !on.insert(bulb) {
                on.remove(&bulb);
            }
        }
        on.into_iter().collect()
    }
}

use std::collections::BinaryHeap;

impl Solution {
    pub fn find_closest_elements(arr: Vec<i32>, k: i32, x: i32) -> Vec<i32> {
        let mut pq = BinaryHeap::new();
        for num in arr {
            let distance = num.abs_diff(x);
            let candidate = (distance, num);
            if pq.len() < k as usize {
                pq.push(candidate);
            } else if pq.peek().is_some_and(|&top| candidate < top) {
                pq.pop();
                pq.push(candidate);
            }
        }

        let mut result: Vec<_> = pq.into_iter().map(|(_, num)| num).collect();
        result.sort_unstable();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_toggle_light_bulbs() {
        run_toggle_light_bulbs_cases(Solution::toggle_light_bulbs);

        {
            let result = std::panic::catch_unwind(|| Solution::toggle_light_bulbs(vec![128]));
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_toggle_light_bulbs_alt() {
        run_toggle_light_bulbs_cases(Solution::toggle_light_bulbs_alt);
    }

    fn run_toggle_light_bulbs_cases(toggle: fn(Vec<i32>) -> Vec<i32>) {
        {
            assert!(toggle(vec![]).is_empty());
        }

        {
            assert!(toggle(vec![2, 1, 2, 1]).is_empty());
        }

        {
            assert_eq!(toggle(vec![5, 2, 5, 2, 2, 1]), vec![1, 2]);
        }

        {
            assert_eq!(toggle(vec![127, 100, 64, 63, 1]), vec![1, 63, 64, 100, 127]);
        }
    }

    #[test]
    fn test_find_closest_elements() {
        {
            let result = Solution::find_closest_elements(vec![1, 2, 3, 4, 5], 4, 3);
            assert_eq!(result, vec![1, 2, 3, 4]);
        }

        {
            let result = Solution::find_closest_elements(vec![1, 1, 2, 3, 4, 5], 4, -1);
            assert_eq!(result, vec![1, 1, 2, 3]);
        }
    }
}
