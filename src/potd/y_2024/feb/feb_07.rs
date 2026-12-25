use crate::Solution;

use std::collections::HashMap;

// 451. Sort Characters By Frequency
// TAGS: Frequency array, strings
impl Solution {
    pub fn frequency_sort(s: String) -> String {
        let mut fq = s.chars().fold(HashMap::new(), |mut f_arr, ch| {
            f_arr.entry(ch).and_modify(|e| *e += 1).or_insert(1);
            f_arr
        });

        let mut vec = fq
            .drain()
            .collect::<Vec<(char, i32)>>();

        vec.sort_by(|(l_ch, l_fq), (r_ch, r_fq)| r_fq.cmp(l_fq).then(l_ch.cmp(r_ch)));

        vec.iter().fold(String::new(), |mut ans, (ch, fq)| {
            for _i in 0..*fq {
                ans.push(ch.to_owned());
            }
            ans
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frequency_sort() {
        {
            let s = String::from("tree");
            let expected = String::from("eert");
            assert_eq!(Solution::frequency_sort(s), expected);
        }

        {
            let s = String::from("cccaaa");
            let expected = String::from("aaaccc");
            assert_eq!(Solution::frequency_sort(s), expected);
        }

        {
            let s = String::from("Aabb");
            let expected = String::from("bbAa");
            assert_eq!(Solution::frequency_sort(s), expected);
        }
    }
}
