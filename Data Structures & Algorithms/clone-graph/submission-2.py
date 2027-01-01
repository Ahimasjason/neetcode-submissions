"""
# Definition for a Node.
class Node:
    def __init__(self, val: int = 0, neighbors: Optional[List['Node']] = None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []
"""

class Solution:
    def cloneGraph(self, node: Optional['Node']) -> Optional['Node']:
        

        state = {}
        def dfs(n):
            if not n: return None
            if n in state:
                return state[n]
            n1 = Node(n.val)
            state[n] = n1

            for neigh in n.neighbors:
                n1_neigh = dfs(neigh)
                n1.neighbors.append(n1_neigh)

            return n1
        return dfs(node)
