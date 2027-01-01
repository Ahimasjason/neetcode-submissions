class Solution:
    def maxAreaOfIsland(self, grid: List[List[int]]) -> int:
        

        visited = set()

        rows = len(grid)
        cols = len(grid[0])


        max_len = 0
        for row in range(rows):
            for col in range(cols):

                if grid[row][col] == 1 and (row, col) not in visited:
                    curr_max = 0
                    stack = [(row, col)]
                    visited.add((row, col))
                    while stack:
                        r, c = stack.pop()
                        curr_max += 1
                        for dx,dy in [(1,0), (-1,0), (0,1),(0,-1)]:
                            nr,nc = r + dx, c + dy

                            if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == 1 and (nr,nc) not in visited:
                                visited.add((nr,nc))
                                stack.append((nr,nc))
                    max_len = max(max_len, curr_max)
        return max_len 
