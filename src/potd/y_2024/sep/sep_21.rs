use crate::Solution;

impl Solution {
    pub fn lexical_order(n: i32) -> Vec<i32> {
        let mut arr = (1..=n).collect::<Vec<_>>();
        arr.sort_by_key(|a| a.to_string());
        arr
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_lexical_order() {
        {
            assert_eq!(
                Solution::lexical_order(13),
                vec![1, 10, 11, 12, 13, 2, 3, 4, 5, 6, 7, 8, 9]
            );
        }
    }
}
