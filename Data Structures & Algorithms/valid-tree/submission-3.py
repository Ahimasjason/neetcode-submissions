class Solution:
    def validTree(self, n: int, edges: List[List[int]]) -> bool:
        
        parent = [-1 for _ in range(n)]


        def find(idx):
            
            while parent[idx] != -1:
                idx = parent[idx]
            return idx
        total_parent = n
        for edge in edges:
            fr = edge[0]
            to = edge[1]
            frp = find(fr)
            top = find(to)
            if frp != top:
                total_parent -= 1
                parent[top] = frp

            else:
                return False

        
        return total_parent == 1