class Solution:
    def minCostClimbingStairs(self, cost: List[int]) -> int:
        

        def recr(idx, memo):
            if idx >= len(cost):
                return 0

            if idx in memo:return memo[idx]
            c = cost[idx]
            first = c + recr( idx + 1, memo);
            second = c + recr(idx + 2, memo)
            memo[idx] = min(first, second)
            return memo[idx]
        return min(recr(0, {}), recr(1, {}))