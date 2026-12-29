class Solution:
    def longestPalindrome(self, s: str) -> str:
        

        curr_max = 0
        curr_rng = -1, -1
        for i in range(len(s)):

            left = i
            right = i
            while left >= 0 and right < len(s) and s[left] == s[right]:
                left -= 1
                right += 1

            
            l = i
            r = i + 1
            while l >= 0  and r < len(s) and s[l] == s[r]:
                l -= 1
                r += 1
            
            fl = ((right - 1)  - (left + 1)) + 1
            sl = ((r -1) - (l +1)) + 1
            if fl > sl  and fl > curr_max:
                curr_rng = left + 1, right
                curr_max = fl
            if sl > fl and sl > curr_max:
                curr_rng = l + 1, r
                curr_max = sl

        if curr_rng == (-1,-1):
            return ""
        return s[curr_rng[0] : curr_rng[1]]