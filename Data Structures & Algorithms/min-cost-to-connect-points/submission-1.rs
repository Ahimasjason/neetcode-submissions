impl Solution {
    pub fn min_cost_connect_points(points: Vec<Vec<i32>>) -> i32 {
         use std::collections::{HashMap, HashSet, BinaryHeap};
    use std::cmp::Reverse;

    let mut cost = 0;
    let mut heap = BinaryHeap::new();
    for i in 0..points.len() {
        let a = &points[i];
        for j in (i+1)..points.len() {
            let b = &points[j];
            let cost  = (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
            heap.push((Reverse(cost), i, j));

        }
    }
    let mut parent = vec![-1; points.len() + 1];
    fn find(idx : usize, parent : &Vec<i32>) -> usize  {

        let mut idx = idx;
        while parent[idx] != -1 {  idx = parent[idx ] as usize}
        idx
    }

    while let Some((Reverse(curr_cost), x, y)) = heap.pop() {

        let first_par = find(x , &parent);
        let second_par = find(y, &parent);
        if first_par != second_par {
            parent[second_par as usize] = first_par as _;
            cost += curr_cost;
        }
        

    }
    cost
    }
}
