class Solution:
    def uniquePaths(self, m: int, n: int) -> int:
        

        def recr(r, c, memo):
            if r == m -1 and c == n -1:
                return 1

            if r >= m or c >= n:
                return 0
            if (r,c) in memo:
                return memo[(r,c)]
            count = 0
            count += recr(r, c+ 1, memo)
            count += recr(r+1, c, memo)
            memo[(r,c)] = count
            return count
        return recr(0,0, {})