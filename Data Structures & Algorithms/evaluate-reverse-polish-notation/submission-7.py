class Solution:
    def evalRPN(self, tokens: List[str]) -> int:
        
        ops = {"+" : int.__add__, "/" : int.__truediv__, "*" : int.__mul__, "-": int.__sub__}

        stack = []

        for tok in tokens :

            if tok in ops:
                sec = int(stack.pop())
                first = int(stack.pop())
                res = ops[tok](first, sec)
                stack.append(res)
            else:
                stack.append(tok)
        return int(stack.pop())