use crate::Solution;

impl Solution {
    pub fn rearrange_array(nums: Vec<i32>) -> Vec<i32> {
        let mut positive = 0;
        let mut negative = 1;
        let mut solution = vec![0; nums.len()];

        for num in nums {
            if num > 0 {
                solution[positive] = num;
                positive += 2;
            } else {
                solution[negative] = num;
                negative += 2;
            }
        }

        solution
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_rearrange_array() {
        {
            let nums = vec![3, 1, -2, -5, 2, -4];
            assert_eq!(Solution::rearrange_array(nums), vec![3, -2, 1, -5, 2, -4]);
        }
    }
}
