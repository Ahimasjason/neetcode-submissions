impl Solution {
    pub fn solve(board: &mut Vec<Vec<char>>) {

        use std::collections::VecDeque;

    let rows = board.len();
    let cols = board[0].len();

    let mut q = VecDeque::new();
    for row in 0..rows {
        if board[row][0] == 'O' {
            q.push_back((row, 0));
        }
        if board[row][cols -1] == 'O' {
            q.push_back((row, cols - 1));
        }
    }

    for col in 0..cols {
        if board[0][col] == 'O' {
            q.push_back((0, col));
        }
        if board[rows -1][col] == 'O' {
            q.push_back((rows -1 , col));
        }
    }

    while let Some((row, col)) = q.pop_front() {

        board[row][col] = 'S';
        if row + 1 < rows && board[row+ 1][col] == 'O' {
            q.push_back((row + 1, col));
        }
        if row as i32 - 1 >= 0 && board[row -1][col] == 'O' {
            q.push_back((row -1 , col));
        }
        if col + 1 < cols && board[row][col + 1] == 'O' {
            q.push_back((row , col + 1));
        }
        if col as i32 -1 >= 0  && board[row][col -1 ]== 'O' {
            q.push_back((row , col -1));
        }
    }

    for row in 0..rows {
        for col in 0..cols {
            if board[row][col] == 'O' {
                board[row][col] = 'X';
            }
            if board[row][col] == 'S' {
                board[row][col] = 'O';
            }
        }
    }
    }
}
