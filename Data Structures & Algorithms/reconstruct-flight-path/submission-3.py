class Solution:
    def findItinerary(self, tickets: List[List[str]]) -> List[str]:
        from collections import defaultdict

        graph = defaultdict(list)

        for tic in tickets:
            fr = tic[0]
            to = tic[1]

            graph[fr].append(to)

        for (k,v) in graph.items():
            v.sort(reverse=True)

        res = []
        
        def dfs(station):
            
            while graph[station]:
                dfs(graph[station].pop())
                
            res.append(station)

        
        dfs("JFK")
        res.reverse()
        return res

