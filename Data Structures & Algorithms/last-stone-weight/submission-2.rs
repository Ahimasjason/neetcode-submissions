impl Solution {
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
        use std::collections::{BinaryHeap};
        // use std::cmp::Reverse;

        let mut heap = stones.into_iter().collect::<BinaryHeap<_>>();

        while heap.len() > 1 {

            let first = heap.pop().unwrap();
            let sec = heap.pop().unwrap();

            if first < sec {
                let diff = sec - first;
                if diff != 0 {
                    heap.push(diff);
                }
            } else {
                let diff = first - sec ;
                if diff != 0 {
                    heap.push(diff);
                }
            }
        }
        heap.pop().unwrap_or_default()
    }
}
