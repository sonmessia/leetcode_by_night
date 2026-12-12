struct Solution;

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        let (n, m) = (s.len(), t.len());
        if n > m {
            return false;
        }
        let (mut p0, mut p1) = (0, 0);
        for i in 0..m {
            if p1 < n && s[p1] == t[i] {
                p1 += 1;
            }
            p1 = p1.max(p0 + 1);
            if p0 < n && s[p0] == t[i] {
                p0 += 1;
            }
        }
        p1 >= n
    }
}
