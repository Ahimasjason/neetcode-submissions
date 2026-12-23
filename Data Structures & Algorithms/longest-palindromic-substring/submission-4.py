class Solution:
    def longestPalindrome(self, s: str) -> str:
        
        if len(s) <= 1: return s

        gl, gr = 0,0

        for i in range(len(s)):


            left = i
            right = i

            while left >= 0 and right < len(s) and s[left] == s[right]:
                left -= 1
                right += 1


            l1 = i
            r1 = i + 1

            while l1 >= 0 and r1 < len(s) and s[l1] == s[r1]:
                l1 -= 1
                r1 += 1

            fp = (right - 1) - (left + 1)  + 1
            sp = (r1 - 1) - (l1 +1) + 1
            if fp  > sp:
                if fp > (gr - gl ):
                    gl = left + 1;
                    gr = right
            else:
                if sp > (gr - gl ):
                    gl = l1 + 1
                    gr = r1
        return s[gl:gr]
