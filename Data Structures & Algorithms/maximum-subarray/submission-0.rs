impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        if nums.is_empty() {return -1}
        let mut max_sum = nums[0];
        let mut curr_sum =  0;

        for n in nums {
            curr_sum = 0.max(curr_sum);
            curr_sum += n;
            max_sum = max_sum.max(curr_sum);
        }


        max_sum
    }
}
