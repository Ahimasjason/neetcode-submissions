class Solution:
    def countComponents(self, n: int, edges: List[List[int]]) -> int:
        

        parent = [-1 for _ in range(n)]

        def find(idx):
            while parent[idx] != -1:
                idx = parent[idx]

            return idx

        total = n

        for edge in edges:
            fr = edge[0]
            to = edge[1]
            frp = find(fr)
            top = find(to)
            if frp != top:
                parent[top] = frp
                total -= 1
        # total_head = 0
        # print(parent)
        # for i in parent:
        #     if i == -1:
        #         total_head += 1
        return total