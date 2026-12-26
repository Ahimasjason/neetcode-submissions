class Solution:
    def canCompleteCircuit(self, gas: List[int], cost: List[int]) -> int:
        
        net_fuel = 0
        curr_fuel = 0
        start_idx  = 0

        for i in range(len(gas)):
            g = gas[i]
            c = cost[i]
            curr_fuel += g
            curr_fuel -= c
            if curr_fuel <= 0:
                curr_fuel = 0
                start_idx = (i + 1) % len(gas)

            net_fuel += g
            net_fuel -= c
            

        return start_idx if net_fuel >= 0 else -1

