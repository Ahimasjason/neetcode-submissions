class MinStack:

    def __init__(self):
        self.stack = []
        self.min_stack = []

    def push(self, val: int) -> None:
        
        self.stack.append(val)
        if not self.min_stack:
            self.min_stack.append([val, 1])
        else:
            if val < self.min_stack[-1][0]:
                self.min_stack.append([val, 1])
            elif val == self.min_stack[-1][0]:
                self.min_stack[-1][1] += 1

    def pop(self) -> None:
        if len(self.stack) == 0: return
        val   = self.stack.pop()
        
        if self.min_stack[-1][0] == val:
            take = self.min_stack.pop()
            take[1] -= 1
            if take[1] != 0:
                self.min_stack.append(take)
        return val 

    def top(self) -> int:
        return self.stack[-1]

    def getMin(self) -> int:
        return self.min_stack[-1][0]
