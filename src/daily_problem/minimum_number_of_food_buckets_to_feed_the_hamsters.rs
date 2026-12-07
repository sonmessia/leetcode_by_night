struct Solution;

impl Solution {
    pub fn minimum_buckets(s: String) -> i32 {
        let s = s.as_bytes();
        let n = s.len();
        let mut ans = 0;
        let mut i = 0;
        while i < n {
            if s[i] == b'H' {
                if i + 1 < n && s[i + 1] == b'.' {
                    ans += 1;
                    i += 2;
                } else if i >= 1 && s[i - 1] == b'.' {
                    ans += 1;
                } else {
                    return -1;
                }
            }
            i += 1;
        }
        ans
    }
}
