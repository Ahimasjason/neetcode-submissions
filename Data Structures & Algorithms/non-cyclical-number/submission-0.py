class Solution:
    def isHappy(self, n: int) -> bool:
        
        def sq(x):

            x = x
            rv = 0
            while x > 0:
                a = x % 10
                rv += (a * a)
                x = x // 10
            return rv

        slow = sq(n)
        fast = sq(slow)
        if slow == 1 or fast == 1:return True
        while True:
          
            slow = sq(slow)
            fast = sq(fast)
            if slow == fast:return False
            if fast == 1:return True
            fast = sq(fast)
            if fast == 1:return True 
            if slow == fast:return False