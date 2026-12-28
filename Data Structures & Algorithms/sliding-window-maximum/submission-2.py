class Solution:
    def maxSlidingWindow(self, nums: List[int], k: int) -> List[int]:
        
        from collections import deque


        rv = []
        q = deque()
       


        for i in range(len(nums)):

            while  q and q[-1][1] <= nums[i]:
                q.pop()

            while  q and q[0][0] <= (i - k)  :
                q.popleft()
            
            q.append((i, nums[i]))
            if i >= k -1:
                rv.append(q[0][1])
        return rv


            