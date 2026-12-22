impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i32 {

    let mut curr_max = nums[0];
    let mut curr_min = nums[0];
    let mut res = nums[0];


    for i in 1..nums.len() {

        let n = nums[i];
        if n < 0 {
            //  now current min is max 
            std::mem::swap(&mut curr_max, &mut curr_min);
        }

        curr_max = n.max( n * curr_max);
        curr_min = n.min(n * curr_min);
        res = res.max(curr_max);
    }


    res
    }
}
