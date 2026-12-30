class Solution:
    def topKFrequent(self, nums: List[int], k: int) -> List[int]:
        from collections import Counter

        cntr = Counter(nums)
        # bucket = [(val,key) for key, val in cntr.items()]
        bucket = [[] for _ in range(len(nums) +1)]
        for (num,cnt) in cntr.items():
            bucket[cnt].append(num)

        res = []
        for i in range(len(nums) , -1, -1):
            for j in bucket[i]:
                res.append(j)
                if len(res) == k:
                    return res
        # bucket.sort(reverse=True)
        # return [bucket[i][1] for i in range(k) ]
        return res