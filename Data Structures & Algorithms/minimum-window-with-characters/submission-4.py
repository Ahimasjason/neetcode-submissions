class Solution:
    def minWindow(self, s: str, t: str) -> str:
        
        from collections import defaultdict
        from collections import Counter

        min_rng = -1,-1

        l = 0
        
        state = defaultdict(int)
        tc = Counter(t)
        have = 0
        for r in range(len(s)):
            state[s[r]] += 1

            if s[r] in tc and tc[s[r]] == state[s[r]]:
                have += 1

            while have == len(tc):
                
                valid_rng = (l, r + 1)
                if min_rng == (-1, -1) or (min_rng[1] - min_rng[0]) > (r - l +1):
                    min_rng = valid_rng
                state[s[l]] -= 1
                if s[l] in tc and state[s[l]] < tc[s[l]]:
                    have -= 1
                l += 1

        if min_rng == (-1,-1):return ""
        return s[min_rng[0]:min_rng[1]]

