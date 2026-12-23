class Solution:
    def coinChange(self, coins: List[int], amount: int) -> int:
        

        def recr(rem, memo):
            if rem == 0:return 0

            count = float('inf')
            if rem in memo:return memo[rem]
            for c in coins:
                if rem - c >= 0 :

                    count = min(count, 1 + recr (rem - c, memo))

            memo[rem] = count
            return count
        ans = recr(amount,  {})
        if ans == float('inf'):
            return -1 
        else: 
            return ans