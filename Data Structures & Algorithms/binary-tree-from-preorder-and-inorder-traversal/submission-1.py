# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right

class Solution:
    def buildTree(self, preorder: List[int], inorder: List[int]) -> Optional[TreeNode]:

        inorder_map = {k : i  for i,k in enumerate(inorder)}
        
        preorder_idx = 0

        def build(l, r):
            nonlocal preorder_idx
            nonlocal inorder_map
            if l > r:return None

            val = preorder[preorder_idx]
            node = TreeNode(val)
            preorder_idx += 1
            inorder_idx = inorder_map[val]
            node.left = build(l, inorder_idx -1);
            node.right = build(inorder_idx + 1 , r)
            return node
            # idx +1  .. inorder_idx
            # inorder_idx + 1 .. len(preorder)
            # left = build(idx + 1);
            # right = build(idx= idx + 1)


        return build(0, len(preorder) -1)