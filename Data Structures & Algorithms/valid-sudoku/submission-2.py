class Solution:
    def isValidSudoku(self, board: List[List[str]]) -> bool:
        
        col_set = set()
        row_set = set()
        for row in range(len(board)):
            for col in range(len(board)):
                if board[row][col] == ".":
                    continue
                if board[row][col] in row_set:
                    return False
                row_set.add(board[row][col])
            row_set.clear()


        for col in range(len(board)):
            for row in range(len(board)):
                if board[row][col] == ".":
                    continue
                if board[row][col] in col_set:
                    return False
                col_set.add(board[row][col])
            col_set.clear()


        
        for i in range(3):
            for j in range(3):
                s = set()
                for k in range (i * 3, (i*3) + 3):
                    for l in range(j * 3, (j * 3) + 3):
                        if board[k][l] == ".":continue
                        if board[k][l] in s:return False
                        s.add(board[k][l])
        return True
