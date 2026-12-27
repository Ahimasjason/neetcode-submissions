class Solution:
    def canPartition(self, nums: List[int]) -> bool:
        
        # if len(nums) % 2 != 0 : return False
        nums_sum = sum(nums)
        if nums_sum % 2 != 0: return False
        def recr(idx, rem , memo):
            if rem < 0 or idx >= len(nums):
                return False
            if rem == 0:return True
            if (idx, rem) in memo:
                return memo[(idx, rem)]

            
            # take this and check
            can_form = recr(idx + 1, rem - nums[idx], memo)
            if can_form:
                memo[(idx, rem)] = True
                return True

            can_form =  recr(idx + 1, rem, memo)
            memo[(idx, rem) ] = can_form
            return can_form
        return recr(0, nums_sum // 2, {})
        