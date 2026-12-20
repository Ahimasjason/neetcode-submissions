impl Solution {
    pub fn pacific_atlantic(heights: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        use std::collections::HashSet;
    let mut res = vec![];

    let mut pacific = HashSet::new();

    let mut atl = HashSet::new();

    let rows = heights.len();
    let cols = heights[0].len();

    fn dfs (row: i32, col: i32, visited: &mut HashSet<(i32, i32)>, prev: i32, heights: &Vec<Vec<i32>>) {
        let rows = heights.len();
        let cols = heights[0].len();
        let idx = (row, col);
        if visited.contains(&idx) {
            return;
        }
        
        if row < 0 || row >= rows as i32 || col < 0 || col >= cols as i32 {
            return;
        }
        
        let prev = if prev == -1 { heights[row as usize][col as usize] } else { prev};

        if prev > heights[row as usize][col as usize] {
            return
        }
        visited.insert((row, col));
        let current = heights[row as usize][col as usize];
        dfs(row + 1, col, visited, current, heights);
        dfs(row - 1, col, visited, current, heights);
        dfs(row , col -1, visited, current, heights);
        dfs(row , col + 1, visited, current, heights);
        
    }

    for c in 0..cols {
        dfs(0, c as i32, &mut pacific, -1, &heights);
        dfs(rows as i32 - 1, c as i32, &mut atl, -1, &heights);
    }

    for r in 0..rows {
        dfs(r as i32, 0, &mut pacific, -1, &heights);
        dfs(r as i32, cols as i32 - 1, &mut atl, -1, &heights);
    }

    for i in 0..rows {
        for j in 0..cols {
            let val = (i as i32, j as i32);
            if pacific.contains(&val) && atl.contains(&val) {
                res.push(vec![i as i32, j as i32]);
            }
        }
    }

    res
    }
}
