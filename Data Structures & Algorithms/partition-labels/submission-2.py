class Solution:
    def partitionLabels(self, s: str) -> List[int]:
        
        d = {}

        for c in range(len(s)):
            d[s[c]] = c



        curr_max = 0

        res = []
        curr_start = 0

        for i in range(len(s)):

            curr_c = s[i]
            curr_max = max(curr_max, d[curr_c])
            if i == curr_max:
                res.append(i - curr_start + 1)
                curr_start =  i + 1



        return res


