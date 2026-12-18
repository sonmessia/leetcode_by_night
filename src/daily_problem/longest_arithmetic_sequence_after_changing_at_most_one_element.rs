struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let (mut prefix, mut suffix) = (vec![0; n], vec![0; n]);
        let mut ans = 2;

        prefix[0] = 1;
        prefix[1] = 2;

        for i in 2..n {
            prefix[i] = if nums[i] - nums[i - 1] == nums[i - 1] - nums[i - 2] {
                prefix[i - 1] + 1
            } else {
                2
            };
        }

        suffix[n - 1] = 1;
        suffix[n - 2] = 2;

        for i in (0..(n - 2)).rev() {
            suffix[i] = if nums[i + 1] - nums[i] == nums[i + 2] - nums[i + 1] {
                suffix[i + 1] + 1
            } else {
                2
            };
        }

        for i in 0..n {
            if i > 0 {
                ans = ans.max(prefix[i - 1] + 1);
            }
            if i < n - 1 {
                ans = ans.max(suffix[i + 1] + 1);
            }

            if i > 0 && i < n - 1 {
                let diff = nums[i + 1] - nums[i - 1];
                if diff % 2 == 0 {
                    let mut length = 1;

                    if i >= 2 && nums[i - 1] - nums[i - 2] == diff / 2 {
                        length += prefix[i - 1];
                    } else {
                        length += 1;
                    }

                    if i + 2 < n && nums[i + 2] - nums[i + 1] == diff / 2 {
                        length += suffix[i + 1];
                    } else {
                        length += 1;
                    }

                    ans = ans.max(length);
                }
            }
        }
        ans
    }
}
