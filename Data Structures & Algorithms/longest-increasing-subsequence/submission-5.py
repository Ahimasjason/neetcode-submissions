class Solution:
    def lengthOfLIS(self, nums: List[int]) -> int:
        

        # keep items in sorted order
        tails = []

        for num in nums:
            #  check where we can place the current number in the tails
            #  since the tails are sorted we can do bin search
            lo, hi = 0, len(tails)
            while lo < hi:
                mid = lo + (hi - lo) // 2
                if num > tails[mid]:
                    lo = mid + 1
                else:
                    hi = mid

            if lo == len(tails):
                tails.append(num)
            else:
                tails[lo] = num
        return len(tails)
                    


