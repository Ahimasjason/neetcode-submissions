class Solution:
    def isValidSudoku(self, board: List[List[str]]) -> bool:
        
        for i in range(9):
            col = set()
            row = set()
            for j in range(9):
                c = board[i][j]
                c2 = board[j][i]
                if c != ".":
                    if c in col:
                        return False
                if c2 != ".":
                    if c2 in row:
                        return False

                col.add(c)
                row.add(c2)


        for i in range(3):
            for j in range(3):
                s = set()
                for row in range(i * 3, (i * 3) + 3):
                    for col in range(j * 3, (j * 3) + 3):
                        if board[row][col] == ".":
                            continue
                        if board[row][col] in s:
                            return False
                        s.add(board[row][col])

        return True

                

