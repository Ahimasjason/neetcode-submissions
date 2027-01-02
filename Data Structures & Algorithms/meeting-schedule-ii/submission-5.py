"""
Definition of Interval:
class Interval(object):
    def __init__(self, start, end):
        self.start = start
        self.end = end
"""

class Solution:
    def minMeetingRooms(self, intervals: List[Interval]) -> int:
        
        merged = []

        for interval in intervals:
            merged.append((interval.start, 1))
            merged.append((interval.end , -1))

        merged.sort()
        rooms = 0
        max_room = 0


        for (_,delta) in merged:
            rooms += delta
            max_room = max(max_room, rooms)


        return max_room