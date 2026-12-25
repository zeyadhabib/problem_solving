use crate::Solution;
use std::collections::VecDeque;

pub struct Dsu {
    sizes: Vec<usize>,
    parents: Vec<usize>,
    vals: Vec<i64>,
}

impl Dsu {
    pub fn new(n: usize, vals: Vec<i64>) -> Self {
        Dsu {
            sizes: vec![1; n],
            parents: (0..n).collect(),
            vals,
        }
    }

    pub fn parent(&mut self, node: usize) -> usize {
        if self.parents[node] == node {
            return node;
        }

        self.parents[node] = self.parent(self.parents[node]);
        self.parents[node]
    }

    pub fn join(&mut self, node1: usize, node2: usize) {
        let p1 = self.parent(node1);
        let p2 = self.parent(node2);

        if p1 == p2 {
            return;
        }

        let (root, child) = if self.sizes[p1] > self.sizes[p2] {
            (p1, p2)
        } else {
            (p2, p1)
        };
        self.parents[child] = root;
        self.sizes[root] += self.sizes[child];
        // Only island roots keep a nonzero total.
        self.vals[root] += std::mem::take(&mut self.vals[child]);
    }
}

impl Solution {
    pub fn count_islands_alt(grid: Vec<Vec<i32>>, k: i32) -> i32 {
        let cols = grid[0].len();
        let k = i64::from(k);
        let vals = grid.iter().flatten().map(|&val| i64::from(val)).collect();
        let mut dsu = Dsu::new(grid.len() * cols, vals);

        for (i, row) in grid.iter().enumerate() {
            for (j, &val) in row.iter().enumerate() {
                if val == 0 {
                    continue;
                }

                let idx = i * cols + j;
                if i > 0 && grid[i - 1][j] != 0 {
                    dsu.join(idx, idx - cols);
                }
                if j > 0 && row[j - 1] != 0 {
                    dsu.join(idx, idx - 1);
                }
            }
        }

        dsu.vals
            .into_iter()
            .map(|sum| i32::from(sum > 0 && sum % k == 0))
            .sum()
    }

    pub fn count_islands(mut grid: Vec<Vec<i32>>, k: i32) -> i32 {
        let (rows, cols) = (grid.len(), grid[0].len());
        let k = i64::from(k);
        let mut queue = VecDeque::new();
        let mut count = 0;

        for i in 0..rows {
            for j in 0..cols {
                if grid[i][j] == 0 {
                    continue;
                }

                // Clear cells when enqueuing them so each is counted only once.
                let mut sum = i64::from(std::mem::take(&mut grid[i][j]));
                queue.push_back((i, j));
                while let Some((row, col)) = queue.pop_front() {
                    for (dr, dc) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                        let r = row.wrapping_add_signed(dr);
                        let c = col.wrapping_add_signed(dc);
                        if r < rows && c < cols && grid[r][c] != 0 {
                            sum += i64::from(std::mem::take(&mut grid[r][c]));
                            queue.push_back((r, c));
                        }
                    }
                }

                count += i32::from(sum % k == 0);
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_count_islands() {
        run_count_islands_cases(Solution::count_islands);
    }

    #[test]
    fn test_count_islands_alt() {
        run_count_islands_cases(Solution::count_islands_alt);
    }

    fn run_count_islands_cases(count_islands: fn(Vec<Vec<i32>>, i32) -> i32) {
        {
            let grid = vec![
                vec![0, 2, 1, 0, 0],
                vec![0, 5, 0, 0, 5],
                vec![0, 0, 1, 0, 0],
                vec![0, 1, 4, 7, 0],
                vec![0, 2, 0, 0, 8],
            ];
            assert_eq!(count_islands(grid, 5), 2);
        }

        {
            let grid = vec![vec![3, 0, 3, 0], vec![0, 3, 0, 3], vec![3, 0, 3, 0]];
            assert_eq!(count_islands(grid, 3), 6);
        }

        {
            let grid = vec![vec![1_000_000; 1_000]; 100];
            assert_eq!(count_islands(grid, 1_000_000), 1);
        }
    }
}
