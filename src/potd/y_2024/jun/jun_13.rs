use crate::Solution;

impl Solution {
    pub fn min_moves_to_seat(mut seats: Vec<i32>, mut students: Vec<i32>) -> i32 {
        seats.sort();
        students.sort();
        seats
            .iter()
            .zip(students.iter())
            .map(|(seat, student)| (*seat - *student).abs())
            .sum::<i32>()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_min_moves_to_seat() {
        {
            assert_eq!(Solution::min_moves_to_seat(vec![3, 1, 5], vec![2, 7, 4]), 4);
        }
    }
}
