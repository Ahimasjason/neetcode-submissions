class Solution:
    def maxProduct(self, nums: List[int]) -> int:
        

        res = curr_max = curr_min = nums[0]
        
        for n in nums[1:]:
            if n < 0 :
                curr_max, curr_min = curr_min, curr_max;


            curr_max = max(n, curr_max * n)
            curr_min = min(n, curr_min * n)
            res = max(res, curr_max)
        return res