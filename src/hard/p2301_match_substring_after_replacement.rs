struct Solution;

impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        // Inputs are ASCII. Only direct replacements from sub to s are allowed.
        let mut allowed = [[false; 128]; 128];
        for pair in mappings {
            allowed[pair[0] as usize][pair[1] as usize] = true;
        }

        s.as_bytes().windows(sub.len()).any(|window| {
            sub.bytes()
                .zip(window)
                .all(|(from, &to)| from == to || allowed[from as usize][to as usize])
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_only_the_occurrences_that_need_it() {
        assert!(Solution::match_replacement(
            "fool3e7bar".into(),
            "leet".into(),
            vec![vec!['e', '3'], vec!['t', '7'], vec!['t', '8']],
        ));
    }

    #[test]
    fn cannot_reverse_a_mapping() {
        assert!(!Solution::match_replacement(
            "fooleetbar".into(),
            "f00l".into(),
            vec![vec!['o', '0']],
        ));
    }

    #[test]
    fn can_reuse_a_mapping_at_different_positions() {
        assert!(Solution::match_replacement(
            "Fool33tbaR".into(),
            "leetd".into(),
            vec![
                vec!['e', '3'],
                vec!['t', '7'],
                vec!['t', '8'],
                vec!['d', 'b'],
                vec!['p', 'b'],
            ],
        ));
    }

    #[test]
    fn cannot_chain_replacements_at_one_position() {
        assert!(!Solution::match_replacement(
            "c".into(),
            "a".into(),
            vec![vec!['a', 'b'], vec!['b', 'c']],
        ));
    }

    #[test]
    fn finds_an_exact_match_after_an_overlapping_near_match() {
        assert!(Solution::match_replacement(
            "aaab".into(),
            "aab".into(),
            vec![],
        ));
    }
}
