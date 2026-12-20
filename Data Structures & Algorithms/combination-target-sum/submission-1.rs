impl Solution {
    pub fn combination_sum(nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {

        fn dfs(idx: usize, nums : &Vec<i32>, remaining: i32, res: &mut Vec<Vec<i32>>, mut partial: Vec<i32>){
            if remaining == 0 {
                res.push(partial);
                return
            }

            if remaining <0  || idx >= nums.len(){
                return
            }
            partial.push(nums[idx]);
            dfs(idx, nums, remaining - nums[idx], res, partial.clone());
            partial.pop();
            dfs(idx + 1, nums, remaining, res, partial);

        }

        let mut res = vec![];
        dfs(0, &nums, target, &mut res, vec![]);
        res
    }
}
