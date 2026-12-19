impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
            use std::collections::HashMap;

            let mut map = HashMap::new();

            fn dfs(idx: usize, num : &Vec<i32> , memo : &mut HashMap<usize, bool>) -> bool {
                if idx == num.len() -1 {
                    return true;
                }
                let n = num[idx];

                for i in 0..n {
                    if memo.contains_key(&(((i + 1) as usize) + idx)) { continue}
                    if dfs((i+1) as usize + idx , num, memo){
                        return true;
                    }
                }
                memo.insert(idx, false);

                false
            }

            dfs(0, &nums, &mut map)
    }
}
