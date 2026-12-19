impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
            // use std::collections::HashMap;

            // let mut map = HashMap::new();

            // fn dfs(idx: usize, num : &Vec<i32> , memo : &mut HashMap<usize, bool>) -> bool {
            //     if idx == num.len() -1 {
            //         return true;
            //     }
            //     let n = num[idx];

            //     for i in 0..n {
            //         if memo.contains_key(&(((i + 1) as usize) + idx)) { continue}
            //         if dfs((i+1) as usize + idx , num, memo){
            //             return true;
            //         }
            //     }
            //     memo.insert(idx, false);

            //     false
            // }

            // dfs(0, &nums, &mut map)
            // [ 2, 0 , 2, 0 ,1]
            let mut end_point = nums.len() as i32  -1;
            let mut i = nums.len() as i32 -1;
            i -= 1;
            while i >= 0 {
                if i + nums[i as usize] >= end_point {
                    end_point = i
                }

                i-= 1;
            }
            end_point == 0
    }
}
