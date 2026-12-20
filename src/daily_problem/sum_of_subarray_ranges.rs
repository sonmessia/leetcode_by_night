struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut stack: Vec<usize> = Vec::with_capacity(n);

        // 1. Tính tổng giá trị lớn nhất của mọi mảng con (Monotonic Decreasing Stack)
        let mut sum_max: i64 = 0;
        for i in 0..=n {
            while let Some(&top) = stack.last() {
                if i == n || nums[top] <= nums[i] {
                    stack.pop();
                    let left = stack.last().map_or(-1_i64, |&idx| idx as i64);
                    let right = i as i64;
                    let mid = top as i64;
                    sum_max += (nums[top] as i64) * (mid - left) * (right - mid);
                } else {
                    break;
                }
            }
            stack.push(i);
        }

        // Tái sử dụng bộ nhớ stack cho lượt thứ hai
        stack.clear();

        // 2. Tính tổng giá trị nhỏ nhất của mọi mảng con (Monotonic Increasing Stack)
        let mut sum_min: i64 = 0;
        for i in 0..=n {
            while let Some(&top) = stack.last() {
                if i == n || nums[top] >= nums[i] {
                    stack.pop();
                    let left = stack.last().map_or(-1_i64, |&idx| idx as i64);
                    let right = i as i64;
                    let mid = top as i64;
                    sum_min += (nums[top] as i64) * (mid - left) * (right - mid);
                } else {
                    break;
                }
            }
            stack.push(i);
        }

        sum_max - sum_min
    }
}
