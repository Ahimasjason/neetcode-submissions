# Definition for singly-linked list.
# class ListNode:
#     def __init__(self, val=0, next=None):
#         self.val = val
#         self.next = next

class Solution:
    def addTwoNumbers(self, l1: Optional[ListNode], l2: Optional[ListNode]) -> Optional[ListNode]:
        

        head = dummy = ListNode()

        rem = 0
        while l1 or l2:
            if l1 and l2:
                curr_sum = rem + l1.val + l2.val
                head.next = ListNode(curr_sum % 10)
                rem = curr_sum // 10
                l1 = l1.next
                l2 = l2.next
                
            elif l1:
                cs  = rem + l1.val
                head.next = ListNode(cs % 10)
                rem = cs // 10
                l1 = l1.next

            elif l2:
                cs  = rem + l2.val
                head.next = ListNode(cs % 10)
                rem = cs // 10
                l2 = l2.next

            head = head.next
        if rem > 0:
            head.next = ListNode(rem)
        return dummy.next
