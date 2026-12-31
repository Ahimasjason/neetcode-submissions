class Solution:
    def subsets(self, nums: List[int]) -> List[List[int]]:
        
        rv = []
        def recr(idx, partial):
            if idx >= len(nums):
                rv.append(partial[:])
                return


            recr(idx + 1 , partial)
            partial.append(nums[idx])
            recr(idx +1, partial)
            partial.pop()
        recr(0,[])
        return rv