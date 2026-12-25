use crate::Solution;

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut remaining = s.as_str();

        for word in &words {
            if remaining.is_empty() {
                break;
            }

            let Some(rest) = remaining.strip_prefix(word) else {
                return false;
            };
            remaining = rest;
        }

        remaining.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_is_prefix_string() {
        {
            let s: String = "iloveleetcode".to_string();
            let words: Vec<String> = vec![
                "i".to_string(),
                "love".to_string(),
                "leetcode".to_string(),
                "apples".to_string(),
            ];

            assert!(Solution::is_prefix_string(s, words));
        }

        {
            let words = vec!["i".to_string(), "love".to_string()];
            assert!(!Solution::is_prefix_string("ilov".to_string(), words));
        }

        {
            let words = vec!["caf\u{e9}".to_string(), "shop".to_string()];
            assert!(Solution::is_prefix_string(
                "caf\u{e9}shop".to_string(),
                words
            ));
        }
    }
}
