class Solution:
    def insert(self, intervals: List[List[int]], newInterval: List[int]) -> List[List[int]]:
        
        intervals.sort()
        new_intervals = []

        i = 0
        while i < len(intervals) and intervals[i][1] < newInterval[0]:
            new_intervals.append(intervals[i])
            i += 1



        new_intervals.append(newInterval)

        #  merge all overlapping 
        while i < len(intervals) and  intervals[i][0] <= new_intervals[-1][1] :
            new_intervals[-1] = [min(new_intervals[-1][0], intervals[i][0]), max(new_intervals[-1][1], intervals[i][1]) ]
            i += 1

        while i < len(intervals):
            new_intervals.append(intervals[i])
            i += 1


        return new_intervals