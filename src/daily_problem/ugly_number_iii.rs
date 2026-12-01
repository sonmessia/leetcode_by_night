struct Solution;

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);
        let mut left: i64 = 1;
        let mut right: i64 = 2_000_000_000_000_000_000;

        while left < right {
            let mid = left + (right - left) / 2;
            let count = Self::count(mid, a, b, c);

            if count < n {
                left = mid + 1;
            } else {
                right = mid;
            }
        }

        left as i32
    }

    fn lcm(x: i64, y: i64) -> i64 {
        (x / Self::gcd(x, y)).saturating_mul(y)
    }

    fn gcd(mut x: i64, mut y: i64) -> i64 {
        while y != 0 {
            let temp = y;
            y = x % y;
            x = temp;
        }
        x
    }

    fn count(x: i64, a: i64, b: i64, c: i64) -> i64 {
        let ab = Self::lcm(a, b);
        let ac = Self::lcm(a, c);
        let bc = Self::lcm(b, c);
        let abc = Self::lcm(ab, c);

        (x / a) + (x / b) + (x / c) - (x / ab) - (x / ac) - (x / bc) + (x / abc)
    }
}
