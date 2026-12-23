class Solution:
    def rob(self, nums: List[int]) -> int:
        

        def recr(idx, memo):
            if idx >= len(nums):
                return 0

            
            if idx in memo:
                return memo[idx]

            
            cash = nums[idx] + recr(idx + 2, memo)
            without = recr(idx + 1, memo)
            memo[idx] = max(cash, without)
            return memo[idx]
        return recr(0, {})
            
