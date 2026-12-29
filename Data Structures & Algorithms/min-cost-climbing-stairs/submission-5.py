class Solution:
    def minCostClimbingStairs(self, cost: List[int]) -> int:
        


        def recr(n, memo):
            if n >= len(cost):
                return 0

            if n in memo:return memo[n]
            ans = min(cost[n] + recr(n + 1, memo), cost[n] + recr(n + 2, memo))
            memo[n] = ans
            return ans

        memo = {}
        return min(recr(0, memo), recr(1, memo))





        