class Solution:
    def climbStairs(self, n: int) -> int:
        
        def recr(n, memo):
            if n < 0 :return 0
            if n == 0:
                return 1
            if n in memo:return memo[n]
            rv = recr(n  - 1, memo) + recr(n - 2, memo)
            memo[n] = rv
            return rv 
        return recr(n, {})



        