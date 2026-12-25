use crate::Solution;

impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {
        if n == 0 {
            return false;
        }

        (n & (n - 1)) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_is_power_of_two() {
        {
            assert!(Solution::is_power_of_two(16));
        }
    }
}
