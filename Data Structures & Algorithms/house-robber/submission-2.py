class Solution:
    def rob(self, nums: List[int]) -> int:
        


        def rob(idx, memo):
            if idx >= len(nums):
                return 0
            
            if idx in memo:
                return memo[idx]

            curr_cost = nums[idx]

            loot = curr_cost + rob(idx + 2, memo)
            dont = rob(idx + 1, memo)
            max_loot = max(loot, dont)
            memo[idx] = max_loot
            return max_loot
        memo = {}
        return max(rob(0, memo), rob(1, memo))