class Solution:
    def carFleet(self, target: int, position: List[int], speed: List[int]) -> int:
        

        fleet = []
        for i in range(len(speed)):

            reach_at = (target - position[i]) / speed[i]
            fleet.append((position[i], reach_at))

    
        fleet.sort(reverse=True)

        stack = []

        for i in range(len(fleet)):
            (position, can_reach) = fleet[i]
            if  stack and can_reach > stack[-1]:
                stack.append(can_reach)
            
            if not stack:
            
                stack.append(can_reach)
        return len(stack)