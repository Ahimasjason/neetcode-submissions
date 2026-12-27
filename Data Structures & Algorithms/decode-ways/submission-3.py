class Solution:
    def numDecodings(self, s: str) -> int:
        

        def recr(idx, memo):
            if idx >= len(s):
                return 1, True
            if s[idx] == "0":
                return 0, False
            if idx in memo:
                return memo[idx]
            count = 0
            res = False
            plus_one =  recr(idx + 1, memo)
            if plus_one[1]:
                # count += 1
                count += plus_one[0]
                res = True
            if (idx + 2 <= len(s)) and int(s[idx:idx+2]) <= 26:
                plus_2 = recr(idx + 2, memo)
                if plus_2[1]:
                    count += plus_2[0]
                    res = True

            memo[idx] = (count, res)
            return (count, res)
        
        return recr(0, {})[0]