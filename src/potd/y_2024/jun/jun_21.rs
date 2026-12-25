use crate::Solution;

impl Solution {
    pub fn max_satisfied(customers: Vec<i32>, grumpy: Vec<i32>, minutes: i32) -> i32 {
        let total = customers
            .iter()
            .zip(grumpy.iter())
            .map(|(&customers, &grumpy)| customers * ((grumpy + 1) % 2))
            .sum::<i32>();

        (0..customers.len())
            .fold((total, total), |(mut sum, ans), idx| {
                sum += customers.get(idx).unwrap_or(&0) * grumpy.get(idx).unwrap_or(&0);
                if let Some(prev) = idx.checked_sub(minutes as usize) {
                    sum -= customers[prev] * grumpy[prev];
                }
                (sum, ans.max(sum))
            })
            .1
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_max_satisfied() {
        {
            let customers = vec![1, 0, 1, 2, 1, 1, 7, 5];
            let grumpy = vec![0, 1, 0, 1, 0, 1, 0, 1];
            assert_eq!(Solution::max_satisfied(customers, grumpy, 3), 16);
        }
    }
}
