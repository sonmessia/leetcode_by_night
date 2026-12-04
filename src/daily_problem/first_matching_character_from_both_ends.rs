struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let s = s.as_bytes();
        for i in 0..s.len() {
            if s[i] == s[s.len() - 1 - i] {
                return i as i32;
            }
        }
        -1
    }
}
