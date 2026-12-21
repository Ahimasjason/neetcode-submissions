impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        use std::collections::HashMap;

    fn recr(idx: usize, nums: &Vec<i32>, memo: &mut HashMap<usize, i32>) -> i32 {

        if idx >= nums.len() {return 0}
        if let Some(loot) = memo.get(&idx) {
            return *loot
        }
        let rob = nums[idx] + recr(idx + 2, nums, memo);
        let dont = recr(idx + 1, nums, memo);
        let res = rob.max(dont);
        memo.insert(idx, res);
        res
    }


    let mut map = HashMap::new();
    recr(0, &nums, &mut map)
    }
}
