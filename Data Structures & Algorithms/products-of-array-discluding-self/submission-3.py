class Solution:
    def productExceptSelf(self, nums: List[int]) -> List[int]:
        
        prefix = [0 for _ in range(len(nums))]
        suffix = [0 for _ in range(len(nums))]
        prev  = 1
        for i in range(0,len(nums)):
            prefix[i] = prev
            prev *= nums[i]
        post = 1
        for i in range(len(nums) -1 , -1 , -1):
            suffix[i] = post
            post *= nums[i]

        return [prefix[i] * suffix[i] for i in range(len(nums))]
