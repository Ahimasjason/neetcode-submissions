impl Solution {
    pub fn divisible_triplet_count(nums: Vec<i32>, d: i32) -> i32 {

        let mut res = 0;
        for i in 0..nums.len() {
            for j in (i+1)..nums.len() {
                for k in (j+1)..nums.len() {
                    if (((nums[i]  % d)  + (nums[j] % d) + (nums[k] % d)) % d) == 0 {
                        res += 1;
                    }
                }
            }
        }
        res
    }
}
