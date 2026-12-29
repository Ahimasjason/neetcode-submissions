class Solution:
    def wordBreak(self, s: str, wordDict: List[str]) -> bool:
        




        seen = set(wordDict)

        def recr(idx, memo):
            if idx >= len(s):
                return True

            if idx in memo:
                return memo[idx]

            for i in range(idx + 1, len(s) +1):
                w = s[idx:i]
                if w in seen:
                    if recr(i, memo):
                        memo[idx] = True
                        return True
            memo[idx] = False
            return False
        return recr(0, {})