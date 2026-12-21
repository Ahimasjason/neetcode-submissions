impl Solution {
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {



        let rows = board.len() ;
        let cols = board[0].len();
        if word.is_empty() { return true}
        let bytes = word.into_bytes();
        for row in 0..rows {
            for col in 0..cols {

                if board[row][col] as u8 == bytes[0] {
                    use std::collections::HashSet;
                

                    fn dfs(board: &Vec<Vec<char>>,  row: usize, col: usize, idx : usize, visited : &mut HashSet<(usize, usize)>, bytes: &Vec<u8>) -> bool {
                        
                        let tr = board.len();
                        let tc = board[0].len();
                        if idx == bytes.len() -1  { return true}
                        visited.insert((row, col));
                        let dirs = [[0, 1], [0,-1], [1,0],[-1, 0]];

                        for dir in dirs {
                            let nr = row as i32 + dir[0];
                            let nc = col as i32 + dir[1];
                            if nr >= 0 && nr <  tr as _ &&  nc < tc as _ && nc >= 0  && board[nr as usize ][nc as usize] == bytes[idx + 1] as char  && !visited.contains(&(nr as _, nc as _)){
                                if dfs(board, nr as _, nc as _, idx + 1, visited, bytes) {
                                    return true
                                }
                            }  
                        }
                        visited.remove(&(row, col));
                        false   
                    }

                    if dfs(&board, row, col, 0, &mut HashSet::new(), &bytes) { return true} 
                }
            }
        }
        false
    }
}
