use crate::Solution;

/*
70. Climbing Stairs
Tags: Dynamic Programming, Fibonacci
*/
impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        
        if n == 1 {
            return 1;
        }

        if n == 2 {
            return 2;
        }
        
        let mut f0 = 1;
        let mut f1 = 2;

        for _i in 3..=n {
            let f2 = f0 + f1;
            f0 = f1;
            f1 = f2;
        }

        f1
    }
}


/*
Leeetcode Problem 2171. Removing Minimum Number of Magic Beans
Tags: Sorting, Prefix Sum, Suffix Sum, Greedy
*/
impl Solution {
    pub fn minimum_removal(beans: Vec<i32>) -> i64 {
        let n = beans.len();
        let mut prefix: i64 = 0;
        let mut suffix: i64 = beans.iter().fold(0, |acc, x| acc + (*x as i64));
        let mut beans = beans;
        beans.sort_unstable();
        let mut min = i64::MAX;

        for (i, count) in beans.into_iter().map(i64::from).enumerate() {
            suffix -= count;
            println!("{prefix} {suffix} {min}");
            min = min.min(prefix + suffix - (n - i - 1) as i64 * count);
            prefix += count;
        }

        min
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_climb_stairs() {
        {
            assert_eq!(Solution::climb_stairs(5), 8);
        }
    }

    #[test]
    fn test_minimum_removal() {
        {
            assert_eq!(Solution::minimum_removal(vec![4, 1, 6, 5]), 4);
        }
    }
}
