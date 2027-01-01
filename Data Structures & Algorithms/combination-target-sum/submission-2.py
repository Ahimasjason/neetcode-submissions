class Solution:
    def combinationSum(self, nums: List[int], target: int) -> List[List[int]]:
        
        rv  = []

        def recr(idx, rem, partial):
            if rem < 0 :return
            if rem == 0:
                rv.append(partial[:])
                return
            if idx == len(nums):
                return

            partial.append(nums[idx])
            recr(idx, rem - nums[idx] , partial)
            partial.pop()
            recr(idx + 1, rem, partial)

        recr(0, target, [])
        return rv