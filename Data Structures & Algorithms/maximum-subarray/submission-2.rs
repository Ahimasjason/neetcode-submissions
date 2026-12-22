impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {

        let mut max = nums[0];
        let mut current_sum = 0;
        for num in nums {
            current_sum += num;
            max = max.max(current_sum);
            if current_sum < 0 {
                current_sum = 0;
            }
        }
        max
    }
}
