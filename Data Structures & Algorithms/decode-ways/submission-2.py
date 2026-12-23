class Solution:
    def numDecodings(self, s: str) -> int:
        


        def recr(idx, memo):
            if idx >= len(s):
                return 1

            
            if s[idx] == "0":return  0
            if idx in memo:return memo[idx]

            
            ways = recr(idx + 1, memo)
            if (idx + 2 ) <=len(s) and int(s[idx:idx + 2]) < 27:
                    ways += recr(idx + 2, memo)
          
            memo[idx]= ways
            return memo[idx]

        return recr(0, {})

                    