class Solution:
    def countComponents(self, n: int, edges: List[List[int]]) -> int:
        
        parent = [-1 for _ in range(n)]

        def find(idx):
            idx = idx
            while parent[idx] != -1:
                idx = parent[idx]
            return idx


        
        for [fr,to] in edges:

            frp = find(fr)
            top = find(to)
            if frp != top:
                parent[top] =frp

        return sum((1  for i in range(n) if parent[i] == -1 ))
    