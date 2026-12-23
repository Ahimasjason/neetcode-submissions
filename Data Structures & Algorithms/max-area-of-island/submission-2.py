class Solution:
    def maxAreaOfIsland(self, grid: List[List[int]]) -> int:
        

        rows  = len(grid)
        cols = len(grid[0])

        def dfs(row, col, visited):
            
            if row >= rows or row  < 0 or col  >= cols or col < 0 or (row, col) in visited or grid[row][col] != 1:return 0
            visited.add((row, col))
            return 1 + dfs(row + 1, col, visited) + dfs(row - 1, col, visited) + dfs(row, col -1, visited) + dfs(row , col + 1, visited) 
            


        
        visited = set()
        max_val = 0
        for row in range(rows):
            for col in range(cols):
                if grid[row][col] == 1 and (row, col) not in visited:
                    max_val = max(max_val , dfs(row, col, visited))

        return max_val

