use crate::Solution;

impl Solution {
    pub fn find_min_arrow_shots(mut points: Vec<Vec<i32>>) -> i32 {
        points.sort();
        
        let mut ans = 1;
        let mut intersection = points[0].clone();

        for point in points {
            let start = point[0].max(intersection[0]);
            let end = point[1].min(intersection[1]);

            if start > end {
                ans += 1;
                intersection = point;
            } else {
                intersection = vec![start, end];
            }
        }
        
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_find_min_arrow_shots() {
        {
            let points = vec![vec![10, 16], vec![2, 8], vec![1, 6], vec![7, 12]];
            assert_eq!(Solution::find_min_arrow_shots(points), 2);
        }
    }
}
