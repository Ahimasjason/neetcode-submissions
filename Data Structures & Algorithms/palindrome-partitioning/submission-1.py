class Solution:
    def partition(self, s: str) -> List[List[str]]:
        


        rv = []
        def recr(idx, partial):
            if idx >= len(s):
                rv.append(partial[:])
                return


            for i in range(idx + 1, len(s) + 1):
                sub = s[idx:i]
                if sub == sub[::-1]:
                    partial.append(sub)
                    recr(i, partial)
                    partial.pop()

        recr(0,[])
        return rv