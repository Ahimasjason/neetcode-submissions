class Solution:
    def coinChange(self, coins: List[int], amount: int) -> int:
        


        def recr(idx, rem, memo):
            if rem < 0 or idx >= len(coins):
                return float('inf')
            if rem == 0:
                return 0


            


            if (idx, rem) in memo:
                return memo[(idx, rem)]

            
            rv = min(1 + recr(idx, rem - coins[idx], memo), recr(idx +1 , rem, memo ))
            memo[(idx, rem)] = rv
            return rv
        rv = recr(0, amount, {})

        return -1 if   rv == float('inf') else rv 