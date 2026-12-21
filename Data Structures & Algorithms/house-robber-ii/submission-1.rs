impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        use std::collections::HashMap;
        if nums.len() == 1 {return nums[0]}

    fn recr(idx: usize, highest : usize, nums: &Vec<i32>, memo: &mut HashMap<usize, i32>) -> i32 {

        if idx >= highest {return 0}
        if let Some(loot) = memo.get(&idx) {
            return *loot
        }
        let rob = nums[idx] + recr(idx + 2,highest, nums, memo);
        let dont = recr(idx + 1, highest, nums, memo);
        let res = rob.max(dont);
        memo.insert(idx, res);
        res
    }


    recr(0,nums.len() -1, &nums, &mut HashMap::new()).max(recr(1,nums.len() , &nums, &mut HashMap::new()))
    }
}
