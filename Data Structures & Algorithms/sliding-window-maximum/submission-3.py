class Solution:
    def maxSlidingWindow(self, nums: List[int], k: int) -> List[int]:
        from collections import deque


        rv = []
        q = deque()
        for r in range(len(nums)):
            num = nums[r]
            while q and num >= q[-1][1] :
                q.pop()

            #  (1, 0), (2, 1), (1,2), (0, 3) , r = 3 , k = 3 r - k = 0 
            while q and q[0][0] <= (r - k):
                q.popleft() 
            q.append((r, num))
            if r >= k - 1:

                rv.append(q[0][1])


        return rv