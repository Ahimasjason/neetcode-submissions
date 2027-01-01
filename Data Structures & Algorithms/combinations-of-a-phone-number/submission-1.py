class Solution:
    def letterCombinations(self, digits: str) -> List[str]:
        if not digits:return []
        table = ["", "abc","def","ghi","jkl","mno","pqrs","tuv", "wxyz"]

        rv = []
        def recr(idx, partial):
            
            if idx == len(digits):
                rv.append(partial[:])
                return


            for c in table[int(digits[idx]) -1]:
                recr(idx + 1, partial + c)

        recr(0, "")
        return rv