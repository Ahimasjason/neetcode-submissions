class Solution:
    def solve(self, board: List[List[str]]) -> None:
        from collections import deque

        q = deque()

        rows = len(board)
        cols = len(board[0])

        for c in range(cols):
            if board[0][c] == "O":
                q.append((0, c))

            if board[rows -1][c] == "O":
                q.append((rows - 1, c))

        for r in range(rows):
            if board[r][0] == "O":
                q.append((r, 0))
            if board[r][cols -1] == "O":
                q.append((r, cols -1))


        
        while q :

            row , col = q.popleft()


            board[row][col] = "+"

            for r, c in [(1,0), (-1, 0), (0, 1), (0, -1)]:
                
                nr = row + r
                nc = col + c

                if nr >= 0 and nr < rows and nc >= 0 and nc < cols and board[nr][nc] == "O":
                    q.append((nr, nc))



        for r in range(rows):
            for c in range(cols):
                if board[r][c] == "+":
                    board[r][c] = "O"
                else:
                    board[r][c] = "X"
        
