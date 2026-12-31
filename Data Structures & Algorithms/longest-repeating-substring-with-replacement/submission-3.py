class Solution:
    def characterReplacement(self, s: str, k: int) -> int:
        
        from collections import defaultdict

        state = defaultdict(int)

        l = 0
        longest = 0
        for r in range(len(s)):
            state[s[r]] += 1

            while ((r - l + 1) - max(state.values())) > k:
                state[s[l]] -= 1
                l += 1

            longest  = max(longest , r -l + 1)

        return longest
