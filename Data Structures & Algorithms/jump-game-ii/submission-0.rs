impl Solution {
    pub fn jump(nums: Vec<i32>) -> i32 {
        
        use std::collections::HashMap;

        let mut map = HashMap::new();

        fn dfs(idx: usize, nums: &Vec<i32>, memo: &mut HashMap<usize, (Option<i32>, bool)>) -> (Option<i32>, bool){

            if idx >= nums.len() -1 {
                return (Some(0), true)
            }
            if let Some(rv) = memo.get(&idx) {
                return rv.clone()
            }
           
            let mut local_cost = None;
            let mut local_reach = false;
            for i in 0..nums[idx] {

                let (cost, can_reach) = dfs( i  as usize+ idx + 1, nums, memo);
                if can_reach {
                    if local_cost.is_none() || (cost.unwrap() + 1) < local_cost.unwrap() {
                        local_cost = Some(cost.unwrap() + 1);
                        local_reach = true;
                    }
                }
            }

            memo.insert(idx, (local_cost, local_reach));
            (local_cost, local_reach)
        }


        dfs(0, &nums, &mut map).0.unwrap()
    }
}
