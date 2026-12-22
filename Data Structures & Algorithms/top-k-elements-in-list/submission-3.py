class Solution:
    def topKFrequent(self, nums: List[int], k: int) -> List[int]:
        
        from collections import Counter
        c = Counter(nums)

        li = [(cnt, num) for num, cnt in c.items()]
        li.sort(reverse=True)
        # print(li)
        return [li[i][1] for i in range(k)]

