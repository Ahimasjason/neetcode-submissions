class Solution:
    def groupAnagrams(self, strs: List[str]) -> List[List[str]]:
        from collections import defaultdict
        d = defaultdict(list)

        for st in strs:
            s = "".join(sorted(st))
            d[s].append(st)

        return list(d.values())