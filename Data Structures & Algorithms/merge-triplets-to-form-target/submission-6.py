class Solution:
    def mergeTriplets(self, triplets: List[List[int]], target: List[int]) -> bool:
        

        x, y, z = 0,0,0
        for tri in triplets[:]:
            if tri[0] > target[0] or tri[1] > target[1] or tri[2] > target[2]:
                continue

            x = max(x, tri[0])
            y = max(y, tri[1])
            z = max(z, tri[2])

        return [x,y,z] == target
            
