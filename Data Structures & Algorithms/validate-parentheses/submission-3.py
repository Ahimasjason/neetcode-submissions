class Solution:
    def isValid(self, s: str) -> bool:
        stack = []

        map = {'}' :'{', ')' :'(', ']':'['}

        for c in s :

            if c  not in map:
                stack.append(c)
            else:
                if not stack:return False
                if stack.pop() != map[c]:
                    return False
        return len(stack) == 0