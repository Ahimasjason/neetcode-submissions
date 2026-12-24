class Solution:
    def maxProfit(self, prices: List[int]) -> int:
        
        max_profit  =  0
        min_price = prices[0]

        for p in  prices[1:]:
            # max_profit = max(p - min_price, max_profit )
            today_profit = p - min_price

            min_price = min(min_price, p)
            max_profit = max(today_profit, max_profit)
            
        return max_profit