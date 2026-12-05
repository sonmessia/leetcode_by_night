struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack = Vec::new();

        for c in s.chars() {
            if let Some(&last) = stack.last() {
                if (last as i32 - c as i32).abs() == 1 || (last as i32 - c as i32).abs() == 25 {
                    stack.pop();
                    continue;
                }
            }
            stack.push(c);
        }

        stack.into_iter().collect()
    }
}
