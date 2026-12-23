class Solution:
    def orangesRotting(self, grid: List[List[int]]) -> int:
        
        from collections import deque

        q = deque()

        rows = len(grid)
        cols = len(grid[0])

        minutes = 0
        fresh = 0
        for row in range(rows):
            for col in range(cols):
                if grid[row][col] == 2:
                    q.append((row, col, 0))
                if grid[row][col] == 1:
                    fresh += 1


        while q :
            row, col, m = q.popleft()
            minutes = max(minutes, m)

            # grid[row][col] = -1

            for (r, c) in [(1,0),(-1,0), (0, 1), (0, -1)]:

                nr = row + r
                nc = col + c

                if nr >=0 and nr < rows and nc >= 0 and nc < cols:
                    if grid[nr][nc] != 0 and  grid[nr][nc] != 2:
                        grid[nr][nc] = 2
                        fresh -= 1
                        q.append((nr, nc, m + 1))
        
        
        return minutes if fresh == 0 else -1


        