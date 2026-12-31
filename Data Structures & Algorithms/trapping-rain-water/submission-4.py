class Solution:
    def trap(self, height: List[int]) -> int:
        
        
        # prefix = []

        # pre_max = 0
        # for i in range(len(height)):
        #     prefix.append(pre_max)
        #     pre_max = max(pre_max, height[i])

        # suff_max = 0
        # suffix = []
        # for i in reversed(range(len(height))):
        #     suffix.append(suff_max)
        #     suff_max = max(height[i], suff_max)

        # suffix.reverse()
        # max_water = 0

        # for i in range(len(height)):
        #     min_height = min(prefix[i], suffix[i]) - height[i]
        #     if min_height > 0:
        #         max_water += min_height

        l = 0
        r = len(height) - 1
        left_max = 0
        right_max = 0
        max_water = 0
        while l < r :
            left_max = max(left_max, height[l])
            right_max = max(right_max, height[r])

            if left_max < right_max:
                
                max_water += (left_max - height[l])
                l += 1
            else:
                max_water += (right_max - height[r])
                r -= 1
        return max_water



        