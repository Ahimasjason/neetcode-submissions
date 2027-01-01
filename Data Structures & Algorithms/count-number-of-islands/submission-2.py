class Solution:
    def numIslands(self, grid: List[List[str]]) -> int:
        

        visited = set()


        rows = len(grid)
        cols = len(grid[0])
        island = 0
        for row in range(rows):
            for col in range(cols):
                if grid[row][col] == "1" and (row, col) not in visited:
                    stack = [(row, col)]
                    island += 1
                    visited.add((row, col))
                    while stack:
                        r,c = stack.pop()
                        
                        for dx, dy in [(1,0),(-1,0), (0,1), (0, -1)]:
                            nr,nc = r + dx, c + dy

                            if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == "1" and (nr, nc) not in visited:
                                visited.add((nr,nc))
                                stack.append((nr, nc))
        return island