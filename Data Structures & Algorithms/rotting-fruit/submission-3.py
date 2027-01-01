class Solution:
    def orangesRotting(self, grid: List[List[int]]) -> int:
        

        from collections import deque


        rows = len(grid)
        cols = len(grid[0])
        q = deque()
        fresh = 0
        for row in range(rows):
            for col in range(cols):
                if grid[row][col] == 2:
                    q.append((row, col,0))
                if grid[row][col] == 1:
                    fresh += 1



        min_days = 0
        while q:
            row, col, cost = q.popleft()
            min_days = max(min_days, cost)
            
            for dx, dy in [(1,0), (-1,0), (0,1), (0, -1)]:
                nr, nc = row + dx, col + dy
                if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == 1:
                    grid[nr][nc] = 2
                    fresh -= 1
                    q.append((nr,nc, cost + 1))


        if fresh == 0:
            return min_days
        return -1

