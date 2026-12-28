class Solution:
    def lengthOfLongestSubstring(self, s: str) -> int:
        

        from collections import defaultdict

        counter = defaultdict(int)


        l = 0
        max_len = 0
        for r in range(len(s)):
            c = s[r]
            counter[c] += 1
            while counter[c] > 1:
                counter[s[l]] -= 1
                l += 1

            
            max_len = max(max_len, r - l + 1)

        return max_len
