struct Solution;

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let (mut num1, mut num2) = (0_i64, 0_i64);
        for num in nums {
            let n = num.max(-num) as i64;
            if num1 < n {
                num2 = num1;
                num1 = n;
            } else if num2 < n {
                num2 = n;
            }
        }
        num1 * num2 * 100_000
    }
}
