# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right

class Solution:
    def kthSmallest(self, root: Optional[TreeNode], k: int) -> int:
        # if not node: reutrn 
        def find_k_smallest(node):
            if node and len(k_smallest) < k:
                # visit left we need k_smallest
                find_k_smallest(node.left)
                
                if len(k_smallest) < k:
                    k_smallest.append(node.val)
                    find_k_smallest(node.right)


        k_smallest = []
        find_k_smallest(root)
        return k_smallest[-1]