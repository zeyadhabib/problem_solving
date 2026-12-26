use crate::Solution;

impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        fn solve(open: i32, closed: i32, curr: &mut String, res: &mut Vec<String>) {
            if closed == 0 {
                res.push(curr.clone());
                return;
            }

            if open > 0 {
                curr.push('(');
                solve(open - 1, closed, curr, res);
                curr.pop();
            }

            if open < closed {
                curr.push(')');
                solve(open, closed - 1, curr, res);
                curr.pop();
            }
        }

        let mut curr = String::with_capacity(2 * n.max(0) as usize);
        let mut res = Vec::new();
        solve(n, n, &mut curr, &mut res);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_generate_parenthesis() {
        {
            assert_eq!(Solution::generate_parenthesis(1), vec!["()"]);
        }

        {
            let mut result = Solution::generate_parenthesis(2);
            result.sort_unstable();
            assert_eq!(result, vec!["(())", "()()"]);
        }

        {
            let mut result = Solution::generate_parenthesis(3);
            result.sort_unstable();
            assert_eq!(
                result,
                vec!["((()))", "(()())", "(())()", "()(())", "()()()"]
            );
        }
    }
}
