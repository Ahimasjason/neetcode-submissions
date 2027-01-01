class Solution:
    def islandsAndTreasure(self, grid: List[List[int]]) -> None:
        

        from collections import deque

        q = deque()

        rows = len(grid)
        cols = len(grid[0])

        for row in range(rows):
            for col in range(cols):
                if grid[row][col] == 0:
                    q.append((row, col,0))



        while q:
            row, col, cost = q.popleft()


            for dx,dy in [(1,0), (-1,0), (0,1), (0,-1)]:
                nr, nc = row + dx, col + dy

                if 0 <= nr < rows and 0 <= nc < cols:
                    if grid[nr][nc] != -1 and grid[nr][nc] > (cost + 1):
                        grid[nr][nc] = cost + 1
                        q.append((nr,nc, cost + 1))
        
