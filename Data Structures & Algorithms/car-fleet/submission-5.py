class Solution:
    def carFleet(self, target: int, position: List[int], speed: List[int]) -> int:
        
        reach_at = [(position[i], (target - position[i]) / speed[i]) for i in range(len(speed))]

        reach_at.sort(reverse=True)

        stack = []

        for i in reach_at:
            #  if the current will reach later than 
            if stack and  i[1] > stack[-1][1]:
                stack.append(i)
            if not stack:
                stack.append(i)

        return len(stack)