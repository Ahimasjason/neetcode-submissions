impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {

        let mut seen = std::collections::HashSet::new();    

        let mut count  = 0;
        use std::collections::HashSet;

        fn dfs(row : usize, col : usize, grid: &Vec<Vec<char>>,  visited: &mut HashSet<(usize, usize)>){

            visited.insert((row, col));

            if (row + 1) < grid.len()  && !visited.contains(&(row + 1, col)) && grid[row+1][col] == '1'{
                dfs(row + 1, col, grid, visited);
            }

            if (col + 1) < grid[0].len() && !visited.contains(&(row, col + 1)) && grid[row][col + 1] == '1' {
                dfs(row, col + 1, grid, visited);
            }
            if (col as i32 - 1) >= 0 && !visited.contains(&(row, col -  1)) && grid[row][col -1] == '1' {
                dfs(row, col -1,grid, visited);
            }

            if (row as i32 - 1) >= 0 && !visited.contains(&(row - 1, col)) && grid[row - 1][col] == '1' {
                dfs(row - 1, col, grid,visited);
            }
        }

        for i in 0..grid.len() {
            for j in 0..grid[0].len() {
                if grid[i][j] == '1' && !seen.contains(&(i,j)){
                   dfs(i,j,&grid, &mut seen);
                   count += 1;
                }
            }
        }

        count
    }
}
