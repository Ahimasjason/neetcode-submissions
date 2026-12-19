impl Solution {
    pub fn max_subarray_sum_circular(nums: Vec<i32>) -> i32 {

            let mut global_max = nums[0];
            for i in 0..nums.len() {
                let mut local_max = nums[i];
                let mut ptr = (i + 1) % nums.len();
                let mut curr_sum = nums[i];
                while ptr != i {
                    curr_sum = 0.max(curr_sum);
                    curr_sum += nums[ptr];
                    local_max = local_max.max(curr_sum);
                    ptr = (ptr + 1) % nums.len();
                }
                global_max = local_max.max(global_max);
            }

            global_max
    }
}
