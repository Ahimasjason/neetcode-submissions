impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {

        fn dfs(idx: usize, nums: &Vec<i32>, mut partial: Vec<i32>, res : &mut Vec<Vec<i32>>) {
            if idx == nums.len() {
                res.push(partial.clone());
                return
            }
            dfs(idx+1, nums,  partial.clone(), res);
            partial.push(nums[idx]);
            dfs(idx + 1, nums, partial, res)
        }
        let mut res = vec![];
        dfs(0, &nums, vec![], &mut res);
        res
    }
}
