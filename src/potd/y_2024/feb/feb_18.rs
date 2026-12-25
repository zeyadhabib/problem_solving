use crate::Solution;

use std::{cmp::Reverse, collections::BinaryHeap};

impl Solution {
    pub fn most_booked(n: i32, meetings: Vec<Vec<i32>>) -> i32 {
        let mut meetings = meetings;
        let mut counts = vec![0; n as usize];
        let mut rooms = BinaryHeap::new();
        for i in 0..n as usize {
            rooms.push(Reverse((0_usize, i)));
        }

        meetings.sort();
        for meeting in meetings {
            while rooms.peek().unwrap().0 .0 < meeting[0] as usize {
                let (_available, idx) = rooms.pop().unwrap().0;
                rooms.push(Reverse((meeting[0] as usize, idx)));
            }

            let (available, idx) = rooms.pop().unwrap().0;
            rooms.push(Reverse((
                available - meeting[0] as usize + meeting[1] as usize,
                idx,
            )));
            counts[idx] += 1;
        }

        counts
            .iter()
            .enumerate()
            .fold((0, 0), |(maxi, maxv), (idx, cnt)| {
                if maxv < *cnt {
                    (idx, *cnt)
                } else {
                    (maxi, maxv)
                }
            })
            .0 as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_most_booked() {
        {
            let meetings = vec![vec![1, 20], vec![2, 10], vec![3, 5], vec![4, 9], vec![6, 8]];
            assert_eq!(Solution::most_booked(3, meetings), 1);
        }
    }
}
