class Solution:
    def rob(self, nums: List[int]) -> int:


        def recr(n, memo):
            if n >= len(nums):
                return 0

            if n in memo:
                return memo[n]

            rob = max(nums[n] + recr( n + 2, memo ), recr(n+1, memo))
            memo[n] = rob
            return rob
        return recr(0,{})
        