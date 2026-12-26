class Solution:
    def threeSum(self, nums: List[int]) -> List[List[int]]:
        nums.sort()
        res = []
        for i in range(len(nums)):
            if i > 0 and nums[i] == nums[i - 1]:
                continue
            mid = i+ 1
            end = len(nums) -1

            while mid < end:
                curr = nums[i] + nums[mid] + nums[end]
                if curr == 0:
                    res.append([nums[i] , nums[mid], nums[end]])
                    mid += 1
                    end -= 1
                    while mid < end and nums[mid -1] == nums[mid]:
                        mid += 1

                    while mid < end and  nums[end +1] == nums[end]:
                        end -= 1
                    

                elif curr < 0:
                    mid += 1
                else:
                    end -=1

        return res
