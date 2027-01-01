class Solution:
    def exist(self, board: List[List[str]], word: str) -> bool:
        

        visited = set()
        def backtrack(row, col, idx ):
            if board[row][col] != word[idx]:
                return False
            if idx == len(word) -1:
                return True

            
            visited.add((row, col))
            for (x,y) in [(1,0), (-1,0), (0,1), (0,-1)]:
                nr = x + row
                nc = y + col
                if nr >= 0 and nr < len(board) and nc >= 0 and nc < len(board[0]) and (nr,nc) not in visited:
                    if backtrack(nr,nc, idx + 1):
                        return True

            visited.remove((row,col))
            return False


        for row in range(len(board)):
            for col in range(len(board[0])):
                if board[row][col] == word[0]:
                    if backtrack(row, col, 0):
                        return True

        return False
