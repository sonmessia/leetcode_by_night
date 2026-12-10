struct Solution;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut map = std::collections::HashMap::new();
        for (idx, num) in nums.iter().enumerate() {
            map.insert(*num, idx);
        }

        for operation in operations {
            let old_value = operation[0];
            let new_value = operation[1];
            if let Some(&idx) = map.get(&old_value) {
                nums[idx] = new_value;
                map.remove(&old_value);
                map.insert(new_value, idx);
            }
        }

        nums
    }
}
