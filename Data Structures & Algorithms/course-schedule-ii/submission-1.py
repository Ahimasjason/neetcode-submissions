class Solution:
    def findOrder(self, numCourses: int, prerequisites: List[List[int]]) -> List[int]:
 
        from collections import defaultdict

        d = defaultdict(list)

        indegree = [0 for _ in range(numCourses)]

        for [a,b] in prerequisites :
            d[b].append(a)
            indegree[a] += 1



        stack = []

        res = []
        for course in range(numCourses):
            if indegree[course] == 0:
                stack.append(course)
                



        while stack:
            course = stack.pop()
            res.append(course)
            for preq in d[course]:
                indegree[preq] -= 1
                if indegree[preq] == 0:
                    stack.append(preq)


        for i in indegree:
            if i != 0 : return []
        return res
