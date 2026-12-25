use crate::Solution;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

// 279. Perfect Squares
// TAGS: DP, top-down
impl Solution {

    pub fn slv_2 (i: i32, n: i32, mem: Rc<RefCell<HashMap<i32, i32>>>) -> i32 {
        if i == n {
            return 0;
        }

        if i > n {
            return i32::MAX / 4;
        }

        if let Some(sol) = mem.borrow().get(&i) {
            return *sol;
        }

        let mut ans = i32::MAX / 4;
        let fin = f64::sqrt(n as f64).ceil() as i32;
        for j in (1..=fin).rev() {
            ans = ans.min(1 + Solution::slv_2(i + j * j, n, mem.clone()));
        }

        mem.borrow_mut().insert(i, ans);
        ans
    }

    pub fn num_squares(n: i32) -> i32 {
        let mem = Rc::new(RefCell::new(HashMap::new()));
        Solution::slv_2(0, n, mem)
    }
}

#[cfg(test)]
mod tests {
    use super::{HashMap, Rc, RefCell, Solution};

    #[test]
    fn test_slv_2() {
        {
            let mem = Rc::new(RefCell::new(HashMap::new()));
            assert_eq!(Solution::slv_2(4, 12, mem), 2);
        }
    }

    #[test]
    fn test_num_squares() {
        {
            assert_eq!(Solution::num_squares(12), 3);
        }
    }
}
