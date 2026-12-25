use crate::Solution;

impl Solution {
    pub fn reverse_string(s: &mut [char]) {
        s.reverse();
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_reverse_string() {
        {
            let mut chars = ['h', 'e', 'l', 'l', 'o'];
            Solution::reverse_string(&mut chars);
            assert_eq!(chars, ['o', 'l', 'l', 'e', 'h']);
        }
    }
}
