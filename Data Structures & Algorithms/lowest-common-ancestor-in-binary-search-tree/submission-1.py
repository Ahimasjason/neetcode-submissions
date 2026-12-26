# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right

class Solution:
    def lowestCommonAncestor(self, root: TreeNode, p: TreeNode, q: TreeNode) -> TreeNode:
        


        def dfs(node):

            if not node:
                return None, 0

            
            #  in this root can i find the left and right
            left = dfs(node.left)
            if left[0]:
                return left
            right = dfs(node.right)
            if right[0]:
                return right

            res =  left[1] + right[1] + int(node == p) + int(node == q)
            return node if res == 2 else None, res

        return dfs(root)[0]