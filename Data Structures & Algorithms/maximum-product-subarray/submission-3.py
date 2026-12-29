class Solution:
    def maxProduct(self, nums: List[int]) -> int:
        

        currr_min = nums[0]
        curr_max = nums[0]
        res = nums[0]
        for num in nums[1:]:

            if num < 0:
                curr_max,currr_min = currr_min, curr_max

            curr_max = max(num, curr_max * num)
            currr_min = min(num, currr_min * num)
            res = max(res, curr_max)

        return res