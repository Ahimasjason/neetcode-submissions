impl Solution {
    pub fn swim_in_water(grid: Vec<Vec<i32>>) -> i32 {

        use std::collections::{BinaryHeap, HashSet};
        use std::cmp::Reverse;


        let mut heap = BinaryHeap::new();

        heap.push((Reverse(grid[0][0]), 0,0));
        let mut visited = HashSet::new();

        let rows = grid.len();
        let cols = grid[0].len();

        while let Some((Reverse(cost), row, col)) = heap.pop() {

            if row == rows -1 && col == cols -1 {
                return cost
            }
            visited.insert((row, col));

            for (r,c) in [(1,0),(-1,0), (0,1), (0, -1)]{
                let nr = row as i32 + r;
                let nc = col as i32 + c;
                if nr>=0 && nr < rows as i32 && nc >= 0 && nc < cols as i32 && !visited.contains(&(nr as usize, nc as usize)){
                    let c = grid[nr as usize][nc as usize];
                    let c = cost.max(c);
                    heap.push((Reverse(c), nr as usize, nc as usize))
                }
            }
            
        }
        -1
    }
}
