class Solution:
    def islandsAndTreasure(self, grid: List[List[int]]) -> None:
        from collections import deque

        q = deque()
        rows = len(grid)
        cols  =  len(grid[0])

        for row in range(rows):
            for col in range(cols):
                if grid[row][col] == 0:
                    q.append((row, col, 0))

        
        while q:
            row, col, cost = q.popleft()
            
            # grid[row][col] = cost
            nc = cost + 1

            for x,y in [(1,0), (-1,0),(0,1),(0,-1)]:
                r = row + x
                c = col + y

                if r >= 0 and r < rows and c >= 0 and c < cols:
                    if grid[r][c] > nc:
                        grid[r][c] = nc
                        q.append((r, c, nc)) 
