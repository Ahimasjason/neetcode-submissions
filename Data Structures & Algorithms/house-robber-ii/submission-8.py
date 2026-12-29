class Solution:
    def rob(self, nums: List[int]) -> int:
        
        if len(nums) == 1:return nums[0]

        def recr(n, high, memo):
            if n >= high:
                return 0

            if n in memo:
                return memo[n]

            rob = max(nums[n] + recr(n + 2, high,  memo), recr(n + 1, high,  memo))
            memo[n] = rob
            return rob
        
        return max(recr(0,len(nums) - 1,  {}), recr(1, len(nums), {}))