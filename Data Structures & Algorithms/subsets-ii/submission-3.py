class Solution:
    def subsetsWithDup(self, nums: List[int]) -> List[List[int]]:
        nums.sort()
        rv = []
        def recr(idx, partial):
            if idx == len(nums):
                rv.append(partial[:])
                return


            # partial.append(nums[idx])
            partial.append(nums[idx])
            recr(idx + 1, partial)
            partial.pop()
            i = idx + 1
            while i < len(nums) and nums[i] == nums[idx]:i+= 1
            
            recr(i, partial)
            

        recr(0, [])
        return rv