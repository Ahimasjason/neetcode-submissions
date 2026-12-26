class Solution:
    def trap(self, height: List[int]) -> int:
        
        prefix = []
        max_prefix = 0
        for i in height:
            prefix.append(max_prefix)
            max_prefix = max(max_prefix, i)

        suffix = []
        max_suffix = 0

        for i in range(len(height) -1, -1, -1):
            suffix.append(max_suffix)
            max_suffix = max(max_suffix, height[i])

        suffix.reverse()


        max_area = 0

        for i in range(len(height)):
            # j = len(height) -  1 -i
            # area = j - i + 1
            min_height = min(prefix[i] , suffix[i]) - height[i]
            if min_height > 0 :
                max_area += min_height
        return max_area
