struct Solution;

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let total: i64 = nums.iter().map(|&num| i64::from(num)).sum();
        let mut prefix = 0;
        let mut best_diff = i64::MAX;
        let mut best_index = 0;

        for (i, &num) in nums.iter().enumerate() {
            prefix += i64::from(num);
            let left_avg = prefix / (i + 1) as i64;
            let right_len = nums.len() - i - 1;
            let right_avg = if right_len == 0 {
                0
            } else {
                (total - prefix) / right_len as i64
            };
            let diff = (left_avg - right_avg).abs();
            if diff < best_diff {
                best_diff = diff;
                best_index = i;
            }
        }

        best_index as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::minimum_average_difference(vec![2, 5, 3, 9, 5, 3]),
            3
        );
        assert_eq!(Solution::minimum_average_difference(vec![0]), 0);
    }

    #[test]
    fn keeps_first_index_when_rounded_averages_tie() {
        assert_eq!(Solution::minimum_average_difference(vec![1, 2, 1]), 0);
    }

    #[test]
    fn empty_suffix_can_win() {
        assert_eq!(Solution::minimum_average_difference(vec![5, 0]), 1);
    }

    #[test]
    fn total_can_exceed_i32() {
        assert_eq!(
            Solution::minimum_average_difference(vec![100_000; 100_000]),
            0
        );
    }
}
