"""
# Definition for a Node.
class Node:
    def __init__(self, val: int = 0, neighbors: Optional[List['Node']] = None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []
"""

class Solution:
    def cloneGraph(self, node: Optional['Node']) -> Optional['Node']:
        

        def recr(node, memo):


            if not node: return

            if node in memo:return memo[node]
            n1 = Node(node.val)
            memo[node] = n1
            for c in node.neighbors:
                n = memo.get(c, recr(c, memo))
                n1.neighbors.append(n)
            return n1 

        return recr(node, {})