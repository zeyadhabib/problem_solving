use crate::Solution;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

impl Solution {
    pub fn uncommon_from_sentences_1(s1: String, s2: String) -> Vec<String> {
        let words_1 = s1.split(' ');
        let words_2 = s2.split(' ');
        let mut map_1 = HashMap::new();
        let mut map_2 = HashMap::new();

        words_1.for_each(|word| {
            *map_1.entry(word).or_insert(0) += 1;
        });
        words_2.for_each(|word| {
            *map_2.entry(word).or_insert(0) += 1;
        });

        let mut ans = Vec::new();
        for (&word, &freq) in map_1.iter() {
            if freq == 1 && !map_2.contains_key(word) {
                ans.push(word.to_string());
            }
        }

        for (word, freq) in map_2 {
            if freq == 1 && !map_1.contains_key(word) {
                ans.push(word.to_string());
            }
        }

        ans
    }
}

impl Solution {
    pub fn uncommon_from_sentences(s1: String, s2: String) -> Vec<String> {
        s1.split_whitespace()
            .chain(s2.split_whitespace())
            .fold(Rc::new(RefCell::new(HashMap::new())), |freq, word| {
                *freq.borrow_mut().entry(word).or_insert(0) += 1;
                freq
            })
            .borrow()
            .iter()
            .filter_map(|(&tup, &freq)| match freq == 1 {
                true => Some(tup.to_string()),
                false => None,
            })
            .collect::<Vec<_>>()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_uncommon_from_sentences_1() {
        run_uncommon_from_sentences_cases(Solution::uncommon_from_sentences_1);
    }

    #[test]
    fn test_uncommon_from_sentences() {
        run_uncommon_from_sentences_cases(Solution::uncommon_from_sentences);
    }

    fn run_uncommon_from_sentences_cases(uncommon: fn(String, String) -> Vec<String>) {
        {
            let mut words = uncommon("this apple is sweet".into(), "this apple is sour".into());
            words.sort_unstable();
            assert_eq!(words, vec!["sour", "sweet"]);
        }
    }
}
