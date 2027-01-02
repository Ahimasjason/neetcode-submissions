class Solution:
    def merge(self, intervals: List[List[int]]) -> List[List[int]]:
        
        intervals.sort()

        rv = []
        rv.append(intervals[0])

        for interval in intervals[1:]:
            if rv[-1][1] < interval[0]:
                rv.append(interval)
                continue
            #  check for overlapping 
            if rv[-1][1] >= interval[0]:
                rv[-1][0] = min(interval[0], rv[-1][0])
                rv[-1][1] = max(interval[1], rv[-1][1])

        return rv