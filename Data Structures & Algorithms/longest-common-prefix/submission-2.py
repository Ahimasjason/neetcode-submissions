class Solution:
    def longestCommonPrefix(self, strs: List[str]) -> str:
        if not strs:return ""
        start_ptr = 0
        if len(strs) == 1:
            return strs[0]

        while True:
            
            for st in range(1, len(strs)):
                if start_ptr < len(strs[st - 1])   and start_ptr < len(strs[st]) and strs[st -1][start_ptr]   == strs[ st][start_ptr]:
                    pass
                else:
                    return strs[0][:start_ptr]

            start_ptr += 1

