impl Solution {
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
        use std::collections::BinaryHeap;
         
         let mut max_heap = BinaryHeap::from(stones);
         while max_heap.len() > 1 {

            let first = max_heap.pop().unwrap();
            let second = max_heap.pop().unwrap();
            let ans = if first > second {
                first - second
            } else {
                second - first
            };
            if ans != 0 {
                max_heap.push(ans);
            }
            
         }

         max_heap.pop().unwrap_or_default()
    }
}
