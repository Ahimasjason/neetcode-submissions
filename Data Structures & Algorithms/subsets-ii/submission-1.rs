impl Solution {
    pub fn subsets_with_dup(nums: Vec<i32>) -> Vec<Vec<i32>> {
             let mut res = vec![];
    let mut nums = nums;
    nums.sort();
    fn dfs(idx: usize, partial: &mut Vec<i32>, nums: &Vec<i32>, res : &mut Vec<Vec<i32>>){
        if idx == nums.len() {
            return res.push(partial.clone());
        }
       
        partial.push(nums[idx]);
        dfs( idx+ 1, partial, nums, res);
        let mut next = idx;
        while next < nums.len() && nums[next] == nums[idx] {next += 1}

        partial.pop();
        dfs(next, partial, nums, res); 

    }
    dfs(0, &mut vec![], &nums, &mut res);
    res
    }
}
