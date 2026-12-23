class Solution:
    def numIslands(self, grid: List[List[str]]) -> int:
        


        def dfs(x,  y, visited):

            if x < 0 or x >= len(grid) or y < 0 or y >= len(grid[0]) or (x,y ) in visited  or grid[x][y] != "1":
                return
            visited.add((x,y))
            dfs(x+1, y, visited)
            dfs(x -1, y, visited)
            dfs(x, y + 1, visited)
            dfs(x, y -1, visited) 

            pass


        visited = set()
        count = 0
        for i in range(0, len(grid)):
            for j in range(0, len(grid[0])):
                if (i,j) not in visited and grid[i][j] == "1":
                    dfs(i,j, visited)
                    count += 1

        return count