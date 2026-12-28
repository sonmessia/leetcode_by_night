struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0i32; n + 1];

        for (i, &r) in lights.iter().enumerate() {
            if r > 0 {
                let left = (i as i32 - r).max(0) as usize;
                let right = (i as i32 + r).min(n as i32 - 1) as usize;
                diff[left] += 1;
                diff[right + 1] -= 1;
            }
        }

        let mut current_light = 0;
        let mut dark_len = 0;
        let mut ans = 0;

        for i in 0..n {
            current_light += diff[i];
            if current_light == 0 {
                dark_len += 1;
            } else if dark_len > 0 {
                ans += (dark_len + 2) / 3;
                dark_len = 0;
            }
        }

        if dark_len > 0 {
            ans += (dark_len + 2) / 3;
        }

        ans
    }
}
