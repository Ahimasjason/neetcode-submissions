class Solution:
    def pacificAtlantic(self, heights: List[List[int]]) -> List[List[int]]:
        
        pac, atl = set(), set()

        rows = len(heights)
        cols = len(heights[0])
        def dfs(row, col, visited):

            visited.add((row, col))

            for dx, dy in [(1,0), (-1,0), (0,1),(0,-1)]:
                nr, nc = dx+row, dy + col
                if 0 <= nr < rows and 0 <= nc < cols and heights[nr][nc] >= heights[row][col] and (nr, nc) not in visited:
                    dfs(nr,nc, visited)

        for c in range(cols):
            if (0, c) not in pac:
                dfs(0,c, pac)
            if (rows - 1, c) not in atl:
                dfs(rows -1, c, atl)

        for r in range(rows):
            if (r,0) not in pac:
                dfs(r,0, pac)
            if (r, cols -1) not in atl:
                dfs(r, cols -1, atl)
        
        
        

        rv = []

        for row in range(rows):
            for col in range(cols):
                if (row, col) in atl and (row, col) in pac:
                    rv.append([row, col])

        return rv
        


        




        