use crate::Solution;

use std::collections::BTreeMap;

impl Solution {
    pub fn is_n_straight_hand(hand: Vec<i32>, group_size: i32) -> bool {
        if group_size <= 0 || !hand.len().is_multiple_of(group_size as usize) {
            return false;
        }

        let mut counts = BTreeMap::new();
        for card in hand {
            *counts.entry(card).or_insert(0_usize) += 1;
        }

        while let Some((first, needed)) = counts.pop_first() {
            if needed == 0 {
                continue;
            }

            for offset in 1..group_size {
                let Some(next) = first.checked_add(offset) else {
                    return false;
                };
                match counts.get_mut(&next) {
                    Some(count) if *count >= needed => *count -= needed,
                    _ => return false,
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_is_n_straight_hand() {
        {
            let hand = vec![1, 2, 3, 2, 3, 4, 1, 2, 3];
            assert!(Solution::is_n_straight_hand(hand, 3));
        }

        {
            assert!(!Solution::is_n_straight_hand(vec![1, 2, 4, 5, 6, 7], 3));
        }

        {
            assert!(!Solution::is_n_straight_hand(vec![1, 1, 2, 2, 3, 4], 3));
        }

        {
            assert!(!Solution::is_n_straight_hand(vec![i32::MAX; 2], 2));
        }
    }
}
