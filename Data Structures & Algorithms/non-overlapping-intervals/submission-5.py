class Solution:
    def eraseOverlapIntervals(self, intervals: List[List[int]]) -> int:
        

        intervals.sort()

        max_prev = intervals[0][1]
        rv = 0
        for interval in intervals[1:]:
            if interval[0] < max_prev:
                max_prev = min(max_prev, interval[1])
                rv += 1
            else:
                max_prev = max(max_prev, interval[1])
        return rv