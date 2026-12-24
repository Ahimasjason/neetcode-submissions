class Solution:
    def canFinish(self, numCourses: int, prerequisites: List[List[int]]) -> bool:
        from collections import defaultdict

        d = defaultdict(list)

        indegree = [0 for _ in range(numCourses)]

        for [a,b] in prerequisites :
            d[b].append(a)
            indegree[a] += 1



        stack = []

        for course in range(numCourses):
            if indegree[course] == 0:
                stack.append(course)




        while stack:
            course = stack.pop()

            for preq in d[course]:
                indegree[preq] -= 1
                if indegree[preq] == 0:
                    stack.append(preq)


        for i in indegree:
            if i != 0 : return False
        return True


            

