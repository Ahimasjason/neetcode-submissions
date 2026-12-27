class Solution:
    def wordBreak(self, s: str, wordDict: List[str]) -> bool:
        
        map = set(wordDict)
        memo = {}
        def recr(idx, map):
            if idx >= len(s):
                return True

            if idx in memo:return memo[idx]
            for i in range(idx + 1 , len(s) + 1 ):

                if s[idx: i] in map and recr(i, map):
                    memo[idx] = True
                    return True
            memo[idx] = False
            return False
        return recr(0, map)
         
