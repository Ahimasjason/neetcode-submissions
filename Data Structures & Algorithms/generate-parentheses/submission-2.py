class Solution:
    def generateParenthesis(self, n: int) -> List[str]:
        
        res = []
        def recr(oc, cc, partial):
            if oc == n and n == cc:
                res.append(partial)
            if oc < n:
                recr(oc + 1, cc, partial + "(")

            if cc < oc :
                recr(oc,cc + 1, partial + ")")
        
        recr(0,0,"")
        return res