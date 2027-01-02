impl Solution {
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {

        use std::collections::BinaryHeap;

        let mut heap = BinaryHeap::from(stones);

        while heap.len() > 1 {

            let x = heap.pop().unwrap();
            let y = heap.pop().unwrap();

            if x < y {
                heap.push(y - x);
            }
            if x > y {
                heap.push( x - y);
            }
        }

        heap.pop().unwrap_or_default()
    }
}
