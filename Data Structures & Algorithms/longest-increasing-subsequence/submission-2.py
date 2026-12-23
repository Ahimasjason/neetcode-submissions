class Solution:
    def lengthOfLIS(self, nums: List[int]) -> int:
        
        memo = {}
        def recr(idx):
            if idx >= len(nums):return 0
            if idx in memo:return memo[idx]

            max_len = 1
            for i in range(idx + 1, len(nums)):
                if nums[i] > nums[idx]:
                    max_len = max(max_len, 1 + recr(i))
            memo[idx] = max_len
            return max_len

        return max(recr(i) for i in range(len(nums))) if nums else 0
                    