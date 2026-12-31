class Solution:
    def checkInclusion(self, s1: str, s2: str) -> bool:
        if len(s1) > len(s2):
            return False

        from collections import Counter


        s1_counter = Counter(s1)
        s2_counter = Counter(s2[:len(s1)])

        if s1_counter == s2_counter:return True

        l = 0
        for r in range(len(s1), len(s2)):
            s2_counter[s2[l]] -= 1
            s2_counter[s2[r]] += 1
            if s1_counter == s2_counter:return True
            l += 1

        return False