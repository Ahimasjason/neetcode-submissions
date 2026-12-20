impl Solution {
    pub fn islands_and_treasure(grid: &mut Vec<Vec<i32>>) {


    use std::collections::VecDeque;

    //  -1 is wall
    //  0  is gate
    //  1  is empty room

    let mut q = VecDeque::new();
    for row in 0..grid.len() {
        for col in 0..grid[0].len() {

            if grid[row][col] == 0 {
                q.push_back((row, col));
            }
        }
    }

    let rows = grid.len();
    let cols = grid[0].len();

    while let Some((row, col)) = q.pop_front() {

        let cost = grid[row][col];
        if row as i32 - 1 >= 0 && grid[row -1][col] != -1 && grid[row -1][col] > cost + 1 {
            grid[row -1][col] = cost + 1;
            q.push_back((row -1, col));
        }
        if col as i32 -1 >= 0 && grid[row][col-1] != -1 && grid[row][col-1] > cost + 1 {
            grid[row][col -1] = cost + 1;
            q.push_back((row, col -1));
        }

        if row + 1 < rows && grid[row + 1][col] != -1 && grid[row + 1][col] > cost + 1 {
            grid[row + 1][col] = cost + 1;
            q.push_back((row + 1, col));
        }


        if col + 1 < cols && grid[row][col + 1] != -1 && grid[row][col + 1] > cost + 1 {
            grid[row][col + 1] = cost + 1;
            q.push_back((row, col + 1));
        }
        
    }
    }
}
