class Solution:
    def findRedundantConnection(self, edges: List[List[int]]) -> List[int]:
        
        parent = [-1 for _ in range(len(edges) + 1)]
        def find(idx):

            while parent[idx] != -1:
                idx = parent[idx]
            return idx

        total = []

        for edge in edges:
            fr = edge[0]
            to = edge[1]
            frp = find(fr)
            top = find(to)
            if frp != top:
                parent[top] = frp
            else:
                total.append(edge)
      
        return total.pop()
