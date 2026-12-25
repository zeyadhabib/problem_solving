use crate::Solution;

use std::{collections::VecDeque, vec};

// 739. Daily Temperatures
impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut st = VecDeque::new();
        let mut ans = vec![0; temperatures.len()];
        for i in 0..temperatures.len() {
            while let Some(top) = st.back() {
                if temperatures[*top] >= temperatures[i] {
                    break;
                }
                ans[*top] = (i - top) as i32;
                st.pop_back();
            }
            st.push_back(i);
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_daily_temperatures() {
        {
            let temperatures = vec![73, 74, 75, 71, 69, 72, 76, 73];
            assert_eq!(
                Solution::daily_temperatures(temperatures),
                vec![1, 1, 4, 2, 1, 1, 0, 0]
            );
        }
    }
}
