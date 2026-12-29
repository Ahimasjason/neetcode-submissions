class Solution:
    def countSubstrings(self, s: str) -> int:
        
        count = 0
        for i in range(len(s)):

            l1 = i
            r1 = i
            while l1 >= 0 and r1 < len(s) and s[l1] == s[r1]:
                l1 -= 1
                r1 += 1
                count += 1

            l2, r2 = i, i+ 1
            while l2 >= 0  and r2 < len(s) and s[l2] == s[r2]:
                l2 -= 1
                r2 += 1
                count += 1

            # one_len = (( r1 - 1) - (l1 + 1)) + 1
            # two_len = (( r2 - 1) - (l2 + 1)) + 1
            # if one_len > two_len and one_len > max_val:
            #     max_val = one_len
            # if two_len > one_len and two_len > max_val:
            #     max_val = two_len
        return count