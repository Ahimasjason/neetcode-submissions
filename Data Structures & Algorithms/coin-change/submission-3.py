class Solution:
    def coinChange(self, coins: List[int], amount: int) -> int:
        
        if amount == 0: return 0

        def recr(rem, memo):
            if rem == 0:
                return 0

            
            if rem in memo:return memo[rem]
            count = float('inf')
            for coin in coins:

                if (rem - coin) >= 0:
                    res = recr(rem - coin, memo)
                    if res != float('inf'):
                        count = min(count, res + 1  )
            memo[rem] = count
            return count 

        

        res  = recr(amount, {})
        if res == float('inf'):
            return -1 
        return res 