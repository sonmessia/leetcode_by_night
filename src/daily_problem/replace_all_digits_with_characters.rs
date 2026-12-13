struct Solution;

impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut result = String::new();
        let chars: Vec<char> = s.chars().collect();

        for i in 0..chars.len() {
            if chars[i].is_digit(10) {
                let prev_char = chars[i - 1];
                let digit = chars[i].to_digit(10).unwrap() as u8;
                let new_char = ((prev_char as u8) + digit) as char;
                result.push(new_char);
            } else {
                result.push(chars[i]);
            }
        }

        result
    }
}
