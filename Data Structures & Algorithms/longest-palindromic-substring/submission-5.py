class Solution:
    def longestPalindrome(self, s: str) -> str:
        
        
        max_range = (-1,-1)

        for i in range(len(s)):

            left = i
            right = i

            while left >= 0 and right  < len(s) and s[left] == s[right]:
                left -= 1
                right += 1
                



            left1 = i 
            right1 = i + 1

            while left1 >= 0 and right1 < len(s) and s[left1] == s[right1]:
                left1 -= 1
                right1 += 1

           

            if ((right - 1) - (left  + 1) +1) > ((right1 - 1) - (left1 + 1) + 1):
                if (max_range[1] - max_range[0]) < ((right - 1) - (left  + 1) +1):
                    max_range = (left + 1, right)
            else:
                if (max_range[1] - max_range[0]) < ((right1 - 1) - (left1  + 1) +1):
                    max_range = (left1 + 1, right1)
        return s[max_range[0]:max_range[1]]