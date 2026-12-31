class Solution:
    def lengthOfLongestSubstring(self, s: str) -> int:
        
        from collections import defaultdict

        state= defaultdict(int)


        l = 0
        longest = 0
        for r in range(len(s)):
            state[s[r]] += 1
            
            while state[s[r]] > 1:
                state[s[l]] -= 1
                l += 1

            longest = max(longest, r - l + 1)

        return longest