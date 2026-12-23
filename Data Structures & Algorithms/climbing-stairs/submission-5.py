class Solution:
    def climbStairs(self, n: int) -> int:
        

        def recr(n, memo):
            if n == 0:return 1
            if n<0 : return 0
            if n in memo:
                return memo[n]
            memo[n] = recr(n -1,memo) + recr(n -2, memo)
            return memo[n]

        return recr(n, {})
        