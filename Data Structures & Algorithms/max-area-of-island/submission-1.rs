impl Solution {
    pub fn max_area_of_island(mut grid: Vec<Vec<i32>>) -> i32 {
      

        fn dfs(row : usize, col: usize, grid : &mut Vec<Vec<i32>>) -> i32 {

            grid[row][col] = 0;
            let mut count = 1;
            if row + 1 < grid.len() && grid[row+1][col] == 1 {
                count += dfs(row + 1, col, grid);
            }

            if col + 1 < grid[0].len() && grid[row][col + 1] == 1 {
                count += dfs(row, col + 1, grid);
            }

            if (row as i32 - 1) >= 0 && grid[row -1][col] == 1 {
                count += dfs(row -1, col, grid);
            }
            if (col as i32 - 1) >= 0 && grid[row ][col -1] == 1 {
                count += dfs(row , col -1, grid);
            }


            count
            
        }

        let mut max = 0;

        for row in 0..grid.len() {
            for col in 0..grid[0].len() {

                if grid[row][col] == 1 {

                    let area = dfs(row, col, &mut grid);
                    max = max.max(area);
                }
            }
        }

        max
    }
}
