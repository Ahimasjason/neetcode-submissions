class Solution:
    def maxProfit(self, prices: List[int]) -> int:
        
        min_price = float('inf')
        max_profit = 0

        for i in range(len(prices)):
            today_profit = prices[i] - min_price
            max_profit= max(max_profit, today_profit)
            min_price = min(prices[i], min_price)

        return max_profit