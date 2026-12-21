impl Solution {
    pub fn min_cost_climbing_stairs(cost: Vec<i32>) -> i32 {

        use std::collections::HashMap;

    
    fn recr(idx: usize, cost: &Vec<i32>, memo : &mut HashMap<usize, i32>) -> i32 {
        if idx >= cost.len() {
            return 0;
        }
        
        if let Some(cost) = memo.get(&idx) {
            return *cost
        }
        let cost1 = cost[idx] + recr(idx + 1, cost, memo);
        let cost2 = cost[idx] + recr(idx + 2, cost, memo);
        let res = cost1.min(cost2);
        memo.insert(idx, res);
        res
    }

    let mut map = HashMap::new();

    recr(0, &cost, &mut map).min(recr(1,&cost, &mut map))

    }
}
