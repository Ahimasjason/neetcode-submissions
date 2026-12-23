class Solution:
    def rob(self, nums: List[int]) -> int:
        
        if len(nums) == 1 : return nums[0]

        def recr(idx, high, memo):
            if idx >= high:return 0

            if idx in memo:
                return memo[idx]

            c = nums[idx] + recr(idx + 2, high, memo)
            s = recr(idx + 1, high, memo)
            memo[idx] = max(c,s)
            return memo[idx]
        return max(recr(0, len(nums) -1, {}), recr(1, len(nums), {})) 