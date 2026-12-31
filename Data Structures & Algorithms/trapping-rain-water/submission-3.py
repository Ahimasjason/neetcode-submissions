class Solution:
    def trap(self, height: List[int]) -> int:
        
        
        prefix = []

        pre_max = 0
        for i in range(len(height)):
            prefix.append(pre_max)
            pre_max = max(pre_max, height[i])

        suff_max = 0
        suffix = []
        for i in reversed(range(len(height))):
            suffix.append(suff_max)
            suff_max = max(height[i], suff_max)

        suffix.reverse()
        max_water = 0

        for i in range(len(height)):
            min_height = min(prefix[i], suffix[i]) - height[i]
            if min_height > 0:
                max_water += min_height

        return max_water



        