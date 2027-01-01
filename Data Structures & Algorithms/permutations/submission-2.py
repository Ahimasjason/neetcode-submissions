class Solution:
    def permute(self, nums: List[int]) -> List[List[int]]:
        


        rv = []
        def recr(idx, partial):
            if idx >= len(nums):
                rv.append(partial[:])
                return

            for i in range(idx , len(nums)):
                partial[i], partial[idx] = partial[idx], partial[i]
                recr(idx + 1, partial)
                partial[i], partial[idx] = partial[idx], partial[i]

        
        recr(0, nums)
        return rv
