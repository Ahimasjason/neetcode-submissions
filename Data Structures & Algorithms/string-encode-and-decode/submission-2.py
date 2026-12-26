class Solution:

    def encode(self, strs: List[str]) -> str:

        res = ""

        for st in strs:
            ln = len(st)
            res += "{}#{}".format(ln, st)
        return res

    def decode(self, s: str) -> List[str]:

        i=0
        res = []
        while i < len(s):
            
            curr_num = 0
            while s[i].isdigit():
                curr_num = (curr_num * 10) + int(s[i])
                i += 1

            if s[i] != '#' :
                raise ValueError("it should be #")

            i+= 1
            res.append(s[i: i + curr_num])
            i += curr_num
        return res

