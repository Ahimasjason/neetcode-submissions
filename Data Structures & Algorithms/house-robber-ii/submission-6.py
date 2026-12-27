class Solution:
    def rob(self, nums: List[int]) -> int:
        
        if len(nums) == 1:
            return nums[0]

        def rob(idx,high_point,  memo):
            if idx >= high_point:
                return 0
            if idx in memo:
                return memo[idx]
            
            cost = nums[idx]
            loot = cost + rob(idx + 2, high_point, memo)
            donot = rob(idx + 1, high_point, memo)
            max_loot = max(loot, donot)
            memo[idx] = max_loot
            return max_loot
        memo = {}
        return max(rob(0, len(nums) -1, {}), rob(1, len(nums), {}))