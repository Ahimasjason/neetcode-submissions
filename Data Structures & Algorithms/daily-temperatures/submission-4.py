class Solution:
    def dailyTemperatures(self, temperatures: List[int]) -> List[int]:
        stack = []

        res = [0 for _ in range(len(temperatures))]
        for temp in range(len(temperatures)):

            while stack and temperatures[stack[-1]] < temperatures[temp]:
                idx = stack.pop()
                res[idx] =  temp - idx
            stack.append(temp)
        return res
