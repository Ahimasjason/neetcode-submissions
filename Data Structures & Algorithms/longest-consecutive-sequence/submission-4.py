class Solution:
    def longestConsecutive(self, nums: List[int]) -> int:
        

        s = set(nums)
        max_len = 0
        while s:
            n = next(iter(s))
            s.remove(n)
            right = n + 1
            while right in s:
                s.remove(right)
                right += 1

            left = n -1

            while left in s:
                s.remove(left)
                left -= 1

            max_len = max(((right - 1) - (left + 1) + 1) , max_len)
        return max_len

                

