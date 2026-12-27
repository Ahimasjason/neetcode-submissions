class Solution:
    def minCostClimbingStairs(self, cost: List[int]) -> int:
        

        def recr(idx, memo):
            nonlocal cost
            if idx >= len(cost) :
                return 0
            if idx in memo:
                return memo[idx]
            curr_cost = cost[idx]
            one_step = curr_cost + recr(idx + 1, memo)
            two_step = curr_cost + recr(idx + 2, memo)

            res = min(one_step, two_step)
            memo[idx] = res
            return res
        memo=  {}
        return min(recr(0, memo), recr(1, memo))