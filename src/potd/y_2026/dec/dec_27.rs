use crate::Solution;

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        match timer {
            0 => "Green".to_string(),
            30 => "Orange".to_string(),
            31..=90 => "Red".to_string(),
            _ => "Invalid".to_string(),
        }
    }
}

use std::{cmp::Reverse, collections::BinaryHeap};

impl Solution {
    pub fn min_cost(n: i32, roads: Vec<Vec<i32>>, apple_cost: Vec<i32>, k: i32) -> Vec<i64> {
        let mut graph = vec![vec![]; n as usize];
        for road in roads {
            let [u, v, c] = road[..] else {
                panic!("row must have 3 values")
            };
            graph[(u - 1) as usize].push((v - 1, c));
            graph[(v - 1) as usize].push((u - 1, c));
        }

        let mut dist: Vec<_> = apple_cost.iter().copied().map(i64::from).collect();
        let mut pq = BinaryHeap::new();
        apple_cost
            .iter()
            .enumerate()
            .for_each(|(node, &apple_cost)| {
                pq.push(Reverse((apple_cost as i64, node)));
            });

        while !pq.is_empty() {
            let (d, u) = pq.pop().unwrap().0;
            if dist[u] < d {
                continue;
            }

            graph[u].iter().for_each(|&(v, c)| {
                if dist[v as usize] > (d as i32 + c * (k + 1)) as i64 {
                    dist[v as usize] = (d as i32 + c * (k + 1)) as i64;
                    pq.push(Reverse((dist[v as usize], v as usize)));
                }
            });
        }
        dist
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_traffic_signal() {
        {
            assert_eq!(Solution::traffic_signal(60), "Red".to_string());
        }

        {
            assert_eq!(Solution::traffic_signal(5), "Invalid".to_string());
        }
    }

    #[test]
    fn test_min_cost() {
        {
            let roads = vec![
                vec![1, 2, 4],
                vec![2, 3, 2],
                vec![2, 4, 5],
                vec![3, 4, 1],
                vec![1, 3, 4],
            ];
            let result = Solution::min_cost(4, roads, vec![56, 42, 102, 301], 2);
            assert_eq!(result, vec![54, 42, 48, 51]);
        }

        {
            let roads = vec![vec![1, 2, 5], vec![2, 3, 1], vec![3, 1, 2]];
            let result = Solution::min_cost(3, roads, vec![2, 3, 1], 3);
            assert_eq!(result, vec![2, 3, 1]);
        }
    }
}
