impl Solution {
    pub fn combination_sum2(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {

         let mut candidates = candidates;
    candidates.sort();
    let mut res = vec![];
    fn dfs(idx: usize, nums : &Vec<i32>, remaining: i32,  mut partial: Vec<i32>, res: &mut Vec<Vec<i32>>){
        if remaining == 0 {
            res.push(partial);
            return;
        }
        if idx == nums.len() || remaining < 0 {
            return
        }
        partial.push(nums[idx]);
        dfs(idx + 1,nums,  remaining - nums[idx], partial.clone(), res);
        
        let mut next = idx + 1;
        while next < nums.len() && nums[next] == nums[idx] { next += 1}; 
        partial.pop();
        dfs(next, nums, remaining , partial, res);
        
    }


    dfs(0, &candidates, target, vec![], &mut res);
    res

    }
}
