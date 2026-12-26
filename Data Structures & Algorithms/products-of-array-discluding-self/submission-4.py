class Solution:
    def productExceptSelf(self, nums: List[int]) -> List[int]:
        prefix = []
        suffix = []

        curr_pre = 1
        for num in nums:
            prefix.append(curr_pre)
            curr_pre = curr_pre * num

        curr_suff = 1

        for num in range(len(nums) - 1, -1, -1):
            suffix.append(curr_suff)
            curr_suff = curr_suff * nums[num]

        res = []
        suffix.reverse()
        for i in range(len(nums)):
            res.append(prefix[i] * suffix[i])
        return res