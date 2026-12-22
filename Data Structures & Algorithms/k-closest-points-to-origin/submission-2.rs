use std::collections::BinaryHeap;

impl Solution {
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {

        use std::cmp::Reverse;
        use std::collections::BinaryHeap;

        let mut heap = BinaryHeap::new();

        for point in points {

            let x = point[0];
            let y = point[1];
            let dist = (x * x) + (y * y);
            heap.push((Reverse(dist), x, y));
        }

        let mut res  = vec![];
        while let Some(item) = heap.pop() {
            res.push(vec![item.1, item.2]);
            if res.len() == k as usize { break}
        }
        res
    }
}
