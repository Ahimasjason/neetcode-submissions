# Definition for singly-linked list.
# class ListNode:
#     def __init__(self, val=0, next=None):
#         self.val = val
#         self.next = next

class Solution:
    def reorderList(self, head: Optional[ListNode]) -> None:
        from collections import deque

        d = deque()

        while head:
            d.append(head)
            head = head.next


        n = dummy =  ListNode()

        while d:
            n.next =  d.popleft()
            n = n.next
            if d:
                n.next = d.pop()
                n = n.next

        # head = dummy.next
        n.next = None