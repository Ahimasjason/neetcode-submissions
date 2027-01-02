class Solution:
    def insert(self, intervals: List[List[int]], newInterval: List[int]) -> List[List[int]]:
        


        i = 0
        rv = []
        while i < len(intervals) and intervals[i][1] < newInterval[0]:
            rv.append(intervals[i])
            i += 1


        rv.append(newInterval)

        while i < len(intervals) and rv[-1][1] >= intervals[i][0]:
            rv[-1][0] = min(rv[-1][0], intervals[i][0])
            rv[-1][1] = max(rv[-1][1], intervals[i][1])
            i+= 1

        while i< len(intervals):
            rv.append(intervals[i])
            i += 1

        return rv
