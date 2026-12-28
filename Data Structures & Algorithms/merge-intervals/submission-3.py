class Solution:
    def merge(self, intervals: List[List[int]]) -> List[List[int]]:
        
        intervals.sort()
        rv = []

        i = 0
        
        for inter in intervals:

            if rv and inter[0] <= rv[-1][1]:
                rv[-1] = [min(inter[0], rv[-1][0]), max(inter[1], rv[-1][1])]
            else:
                rv.append(inter)

        return rv