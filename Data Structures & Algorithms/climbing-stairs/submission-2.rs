impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        use std::collections::HashMap;
        
        fn recr(n: i32, memo: &mut HashMap<i32, i32>) -> i32 {

            if n == 0 { return 1}
            if n<0 {return 0}
            if let Some(cost) = memo.get(&n){
                return *cost
            }
            let c  = recr(n -1, memo) + recr(n -2, memo);
            memo.insert(n, c);
            c
            
        }

        recr(n, &mut HashMap::new())
    }
}
