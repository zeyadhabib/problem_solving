use crate::Solution;

impl Solution {
    fn gcd(mut a: i64, mut b: i64) -> i64 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }

    fn lcm(a: i64, b: i64) -> i64 {
        (a / Self::gcd(a, b)) * b
    }

    fn binary_search(mut st: i32, mut fin: i32, comp: impl Fn(i32) -> bool) -> i32 {
        while st <= fin {
            let mid = (fin - st) / 2 + st;
            if comp(mid) {
                st = mid + 1;
            } else {
                fin = mid - 1;
            }
        }

        st
    }

    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let [n, a, b, c] = [n, a, b, c].map(i64::from);
        let (lcm_ab, lcm_ac, lcm_bc) = (Self::lcm(a, b), Self::lcm(a, c), Self::lcm(b, c));
        let lcm_abc = Self::lcm(lcm_ab, c);
        let below_target = |num: i32| {
            let num = i64::from(num);
            let count = num / a + num / b + num / c - num / lcm_ab - num / lcm_ac - num / lcm_bc
                + num / lcm_abc;
            count < n
        };
        Self::binary_search(0, 2_000_000_000, below_target)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;
    #[test]
    fn test_nth_ugly_number() {
        {
            let n: i32 = 3;
            let a: i32 = 2;
            let b: i32 = 3;
            let c: i32 = 5;
            assert_eq!(Solution::nth_ugly_number(n, a, b, c), 4);
        }

        {
            let n: i32 = 4;
            let a: i32 = 2;
            let b: i32 = 3;
            let c: i32 = 4;
            assert_eq!(Solution::nth_ugly_number(n, a, b, c), 6);
        }

        {
            let n: i32 = 5;
            let a: i32 = 2;
            let b: i32 = 11;
            let c: i32 = 13;
            assert_eq!(Solution::nth_ugly_number(n, a, b, c), 10);
        }
    }

    #[test]
    fn handles_large_intermediate_values() {
        assert_eq!(Solution::nth_ugly_number(2, 65_536, 65_537, 65_536), 65_537);
        assert_eq!(
            Solution::nth_ugly_number(1_000_000_000, 2, 2, 2),
            2_000_000_000
        );
    }
}
