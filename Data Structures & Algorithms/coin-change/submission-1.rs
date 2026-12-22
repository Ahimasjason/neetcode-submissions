impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {


    use std::collections::HashMap;

    fn recr(rem : i32, coins : &Vec<i32>, memo : &mut HashMap<i32, i32>) -> i32 {
        if rem == 0 { return 0}

        if rem < 0  {return -1}
        if let Some(&cost) = memo.get(&rem) {
            return cost
        }
        let mut cost = i32::MAX;
        for c in coins {
            let times = recr(rem - *c, coins, memo);
            if times !=  -1 {
                cost = cost.min(times + 1);
            }
        }   
        let cost = if cost != i32::MAX {
            
            cost
        } else  { -1 };
        memo.insert(rem, cost);
        cost
        
        
    }
    recr(amount, &coins, &mut HashMap::new())
    }
}
