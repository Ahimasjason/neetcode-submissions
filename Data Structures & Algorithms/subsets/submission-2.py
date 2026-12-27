class Solution:
    def subsets(self, nums: List[int]) -> List[List[int]]:
        

        res = []
        def recr(idx, partial):
            if idx == len(nums):
                res.append(partial[:])
                return



            recr(idx + 1, partial)
            partial.append(nums[idx])
            recr(idx +1, partial)
            partial.pop()

        recr(0, [])
        return res