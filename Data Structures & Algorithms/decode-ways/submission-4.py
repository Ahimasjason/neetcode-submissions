class Solution:
    def numDecodings(self, s: str) -> int:
        

        def recr(n, memo):
            if n >= len(s):
                return 1, True

            if s[n] == "0":
                return 0, False

            if n in memo:return memo[n]

            count  = 0
            st = True
            i, is_succed = recr(n + 1, memo)
            if is_succed:
                # count += 1
                count += i

            if  (2 + n ) <= len(s) and int(s[n:n+2]) <= 26:
                i, su = recr(n + 2, memo)
                if su:
                    count += i 

            memo[n] = count, st
            return count, st
        return recr(0, {})[0]