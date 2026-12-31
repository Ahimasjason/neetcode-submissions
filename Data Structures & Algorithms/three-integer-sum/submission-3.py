class Solution:
    def threeSum(self, nums: List[int]) -> List[List[int]]:
        
        nums.sort()

        rv = []
        for i in range(len(nums) - 2 ):
            if i > 0 and nums[i-1] == nums[i]:continue 
            l = i + 1
            r = len(nums) - 1

            while l < r:

                cs = nums[i] + nums[l] + nums[r]
                if cs == 0:
                    s = [nums[i], nums[l], nums[r]]
                    rv.append(s)
                    l += 1
                    r -= 1

                    while l < r and nums[l] == nums[l -1]:
                        l += 1

                    while r > l and nums[r] == nums[r + 1]:
                        r -= 1

                elif cs < 0:
                    l += 1
                else:
                    r -= 1
            
        return rv




