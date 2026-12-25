use crate::Solution;

use std::{cell::RefCell, rc::Rc};

type Vec1 = Vec<i32>;
type Vec2 = Vec<Vec1>;
type Vec3 = Vec<Vec2>;
pub struct Ctx(usize, usize, Rc<RefCell<Vec3>>, Rc<Vec2>);

// 1463. Cherry Pickup II
// TAGS: DP, DFS, Memoization, top-down, tuple struct
impl Solution {
    pub fn slv_3(r_i: usize, r1_j: i32, r2_j: i32, Ctx(m, n, mem, grid): Ctx) -> i32 {
        if r_i >= m || r1_j >= n as i32 || r2_j >= n as i32 || r1_j < 0 || r2_j < 0 {
            return 0;
        }

        let imut_mem = mem.borrow();
        if imut_mem[r_i][r1_j as usize][r2_j as usize] != -1 {
            return imut_mem[r_i][r1_j as usize][r2_j as usize];
        }
        drop(imut_mem);

        let mut ans = 0;
        let r1 = grid[r_i][r1_j as usize];
        let r2 = if r1_j != r2_j {
            grid[r_i][r2_j as usize]
        } else {
            0
        };

        for off1 in -1..=1 {
            for off2 in -1..=1 {
                ans = ans.max(
                    r1 + r2
                        + Solution::slv_3(
                            r_i + 1,
                            r1_j + off1,
                            r2_j + off2,
                            Ctx(m, n, mem.clone(), grid.clone()),
                        ),
                );
            }
        }

        let mut mut_mem = mem.borrow_mut();
        mut_mem[r_i][r1_j as usize][r2_j as usize] = ans;
        ans
    }

    pub fn cherry_pickup_old(grid: Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();
        let mem = vec![vec![vec![-1; n]; n]; m];
        Solution::slv_3(
            0,
            0,
            n as i32 - 1,
            Ctx(m, n, Rc::new(RefCell::new(mem)), Rc::new(grid)),
        )
    }
}

impl Solution {
    pub fn cherry_pickup(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid[0].len();
        let mut ans = 0;
        let mut dp = vec![vec![vec![i32::MIN / 4; n]; n]; 2];

        dp[0][n - 1][0] = grid[0][0] + grid[0][n - 1];
        dp[0][0][n - 1] = grid[0][0] + grid[0][n - 1];

        for row in grid.iter().skip(1) {
            for j in 0..n as i32 {
                for k in 0..n as i32 {
                    for oj in -1..=1 {
                        for ok in -1..=1 {
                            if (j + oj) < n as i32 && (j + oj) >= 0 && (k + ok) < n as i32 && (k + ok) >= 0
                            {
                                let rj = row[j as usize];
                                let rk = match j == k {
                                    true => 0,
                                    false => row[k as usize],
                                };
                                dp[1][j as usize][k as usize] = dp[1][j as usize][k as usize]
                                    .max(rj + rk + dp[0][(j + oj) as usize][(k + ok) as usize]);
                                ans = ans.max(dp[1][j as usize][k as usize]);
                            }
                        }
                    }
                }
            }
            dp[0] = dp[1].clone();
            dp[1] = vec![vec![0; n]; n];
        }

        ans
    }
}

#[cfg(test)]
mod tests {
    use super::{Ctx, Rc, RefCell, Solution};

    #[test]
    fn test_slv_3() {
        {
            let grid = Rc::new(vec![vec![1, 2, 3], vec![4, 6, 5]]);
            let mem = Rc::new(RefCell::new(vec![vec![vec![-1; 3]; 3]; 2]));
            assert_eq!(Solution::slv_3(1, 1, 1, Ctx(2, 3, mem, grid)), 6);
        }
    }

    #[test]
    fn test_cherry_pickup_old() {
        run_cherry_pickup_cases(Solution::cherry_pickup_old);
    }

    #[test]
    fn test_cherry_pickup() {
        run_cherry_pickup_cases(Solution::cherry_pickup);
    }

    fn run_cherry_pickup_cases(cherry_pickup: fn(Vec<Vec<i32>>) -> i32) {
        {
            let grid = vec![vec![3, 1, 1], vec![2, 5, 1], vec![1, 5, 5], vec![2, 1, 1]];
            assert_eq!(cherry_pickup(grid), 24);
        }
    }
}
