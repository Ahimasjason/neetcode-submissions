class Solution:
    def canPartition(self, nums: List[int]) -> bool:
        

        curr_sum = sum(nums)
        if curr_sum %2 != 0:return False

        def recr(idx, rem, memo):
            if rem < 0 : return False
            if rem == 0:return True
            if idx >= len(nums):return False

            if (idx, rem) in memo:
                return memo[(idx, rem)]

            if (rem - nums[idx] ) >= 0:
                if recr(idx + 1, rem - nums[idx]  , memo):
                    memo[(idx, rem)] = True
                    return True
            rv = recr(idx + 1, rem, memo)
            memo[(idx, rem)] = rv 
            return rv

        return recr(0, curr_sum // 2, {})

        