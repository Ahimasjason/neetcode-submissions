impl Solution {
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {

        use std::collections::VecDeque;

    let mut max_days = 0;
    let mut q = VecDeque::new();

    // 0 representing an empty cell
    // 1 representing a fresh fruit
    // 2 representing a rotten fruit
    let rows = grid.len();
    let cols = grid[0].len();
    let mut fresh_fruits = 0;
    for row in 0..rows {
        for col in 0..cols {
            let fruit = grid[row][col];
            if fruit == 2 {
                q.push_back(((row, col), 0));
            }
            if fruit == 1 {
                fresh_fruits += 1;
            }
            
        }
    }
    while let Some(((row, col), cost)) = q.pop_front() {

        max_days = max_days.max(cost);
        //  update the neighbours with the cost 
        if row + 1 < rows && grid[row+1][col] == 1{
             
             q.push_back(((row + 1, col), cost + 1));
             grid[row + 1][col] = 2;
             fresh_fruits -= 1;
        }

        if row  as i32 -1 >= 0  && grid[row -1][col] == 1 {
            q.push_back(((row -1 , col), cost + 1));
            grid[row - 1][col] = 2;
            fresh_fruits -= 1;
        }
        if col  as i32 -1 >= 0  && grid[row ][col - 1] == 1 {
            q.push_back(((row , col -1), cost + 1));
            grid[row][col -1] = 2;
            fresh_fruits -= 1;
            
        }
        if col  + 1 < cols  && grid[row ][col + 1] == 1 {
            q.push_back(((row , col + 1), cost + 1));
            grid[row ][col + 1] = 2;
            fresh_fruits -= 1;
        }

    }

    if fresh_fruits > 0 {
        return -1
    }
    max_days
    }
}
