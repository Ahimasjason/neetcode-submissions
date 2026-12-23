class Solution:
    def pacificAtlantic(self, heights: List[List[int]]) -> List[List[int]]:
        atl = set()
        pac = set()
        rows = len(heights)
        cols = len(heights[0])



        def dfs(row, col, visited):

            visited.add((row, col))
            for (r, c) in [(1,0) , (-1, 0) , (0,1),(0,-1)]:
                nr = row + r
                nc = col + c
                if nr < rows and nr >= 0 and nc >= 0 and  nc < cols and (nr, nc) not in visited and heights[nr][nc] >= heights[row][col] :
                    dfs(nr, nc, visited)
                
        
        
        for c in range(cols):
            if (0, c) not in pac:
                dfs(0,c, pac)
            if (rows -1, c) not in atl:
                dfs(rows -1, c, atl)


        for r in range(rows):
            if (r, 0) not in pac:
                dfs(r, 0, pac)
            if (r, cols -1) not in atl:
                dfs(r, cols -1, atl)

        
        res = []

        for r in range(rows):
            for c in range(cols):
                if (r, c) in atl and (r,c) in pac:
                    res.append([r,c])
        return res
            