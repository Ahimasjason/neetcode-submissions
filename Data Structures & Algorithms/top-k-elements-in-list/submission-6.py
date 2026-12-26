class Solution:
    def topKFrequent(self, nums: List[int], k: int) -> List[int]:
        # nums.sort()
        # nums.reverse()
        # res = []
        # ptr = 0
        # while len(res) < k and ptr < len(nums):
        #     res.append(nums[ptr])
        #     ptr += 1
        #     while ptr < len(nums) and nums[ptr] == nums[ptr -1] :
        #         ptr += 1

        from collections import Counter
        cnter = Counter(nums)
        res = [(val, key) for key, val in cnter.items()]
        res.sort()
        res.reverse()
        return [res[i][1] for i in range(k)]