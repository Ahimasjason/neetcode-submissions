class Solution:
    def topKFrequent(self, nums: List[int], k: int) -> List[int]:
        from collections import Counter

        cntr = Counter(nums)
        bucket = [(val,key) for key, val in cntr.items()]

        bucket.sort(reverse=True)
        return [bucket[i][1] for i in range(k) ]