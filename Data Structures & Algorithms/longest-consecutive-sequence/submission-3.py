class Solution:
    def longestConsecutive(self, nums: List[int]) -> int:
        
        s = set(nums)

        longest = 0
        while s:
            num = next(iter(s))
            left = num
            right = num + 1
            while left in s:
                s.remove(left)
                left -= 1

            while right in s:
                s.remove(right)
                right += 1

            longest = max(longest, ((right  -1 ) - (left + 1) + 1) )

        return longest