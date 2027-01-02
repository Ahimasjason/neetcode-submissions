class Solution:
    def findItinerary(self, tickets: List[List[str]]) -> List[str]:
        
        from collections import defaultdict

        graph = defaultdict(list)

        for [fr, to] in tickets:
            graph[fr].append(to)

        
        for val in graph.values():
            val.sort(reverse=True)

        rv = []
        def dfs(fr):

            while graph[fr]:
                to = graph[fr].pop()
                dfs(to)

            rv.append(fr)

        dfs("JFK")
        rv.reverse()
        return rv