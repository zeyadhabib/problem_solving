use crate::Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut stack: Vec<usize> = Vec::with_capacity(nums.len());
        let mut sum_extrema = |should_pop: fn(i32, i32) -> bool| {
            let mut sum = 0_i128;
            for right in 0..=nums.len() {
                // Pop while nums[right] is >= the top value for maxima, or <= it for
                // minima. Each pop fixes that index's right boundary. Ties go to the
                // rightmost occurrence. At right == nums.len(), the first condition
                // drains the stack without reading past the end.
                while let Some(mid) = stack
                    .pop_if(|&mut mid| right == nums.len() || should_pop(nums[mid], nums[right]))
                {
                    // The new top points to the nearest strictly greater (maxima) or
                    // smaller (minima) value on the left, or -1 if there is none.
                    let left = stack.last().map_or(-1, |&i| i as i128);
                    let value = i128::from(nums[mid]);
                    let (mid, right) = (mid as i128, right as i128);

                    // nums[mid] is the local max or min for every subarray with
                    // left < start <= mid <= end < right.
                    // Max example: in [1, 3, 2, 4], the 4 pops 2, then 3. For 3,
                    // (left, mid, right) = (-1, 1, 3). Two starts and two ends give
                    // [3], [1, 3], [3, 2], [1, 3, 2], contributing 2 * 2 * 3 = 12.
                    sum += (mid - left) * (right - mid) * value;
                }

                if right < nums.len() {
                    stack.push(right);
                }
            }
            sum
        };

        let maxima = sum_extrema(|top, next| top <= next);
        let minima = sum_extrema(|top, next| top >= next);
        i64::try_from(maxima - minima).expect("sum of subarray ranges exceeds i64")
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn handles_repeated_extrema_and_negative_values() {
        assert_eq!(Solution::sub_array_ranges(vec![1, 3, 3]), 4);
        assert_eq!(Solution::sub_array_ranges(vec![4, -2, -3, 4, 1]), 59);
    }

    #[test]
    fn avoids_overflow_when_only_the_ranges_fit_in_i64() {
        let mut nums = vec![i32::MAX; 100_000];
        nums[0] = i32::MIN;
        assert_eq!(
            Solution::sub_array_ranges(nums),
            99_999 * i64::from(u32::MAX)
        );
    }
}
