struct Solution;

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut ans = 1;
        let (mut pref, mut suff) = (vec![1; n], vec![1; n]);
        for i in 1..n {
            if nums[i - 1] <= nums[i] {
                pref[i] = pref[i - 1] + 1;
            }
        }
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                suff[i] = suff[i + 1] + 1;
            }
        }
        for i in 0..n {
            ans = ans.max(pref[i]).max(suff[i]);
            if i > 0 {
                ans = ans.max(pref[i - 1] + 1);
            }
            if i < n - 1 {
                ans = ans.max(suff[i + 1] + 1);
            }
            if i > 0 && i < n - 1 && nums[i - 1] <= nums[i + 1] {
                ans = ans.max(pref[i - 1] + 1 + suff[i + 1]);
            }
        }
        ans
    }
}
