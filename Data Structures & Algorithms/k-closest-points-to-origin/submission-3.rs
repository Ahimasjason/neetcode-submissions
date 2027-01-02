use std::collections::BinaryHeap;

impl Solution {
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {

        use std::collections::BinaryHeap;
        use std::cmp::Reverse;


        let mut heap = BinaryHeap::new();

        for point in points {

            let x = point[0];
            let y = point[1];
            let res = (x * x) + (y * y);
            heap.push((Reverse(res), point))
        }


        let mut res = vec![];

        while let Some((Reverse(_), point)) = heap.pop() {
            res.push(point);
            if res.len() == k as usize {
                break;
            }
        }
        res
    }
}
