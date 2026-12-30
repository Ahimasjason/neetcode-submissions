class Solution:

    def encode(self, strs: List[str]) -> str:
        rv = ""

        for st in strs:
            st_len = len(st)
            rv += f"{st_len}#{st}"
        return rv


    def decode(self, s: str) -> List[str]:

        rv = []

        i = 0
        while i < len(s):

            num = 0

            while i < len(s) and s[i].isdigit():
                num = (num * 10) + int(s[i])
                i += 1

            
            if s[i] == '#':
                i += 1

            rv.append(s[i:i+num])
            i += num
        return rv