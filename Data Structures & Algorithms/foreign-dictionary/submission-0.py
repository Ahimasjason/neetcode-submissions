class Solution:
    def foreignDictionary(self, words: List[str]) -> str:
        
        from collections import defaultdict
        from collections import  deque

        graph = {c: set() for w in words for c in w}
        indegree = {c : 0 for c in graph}

        for i in range(len(words) - 1):
            w1, w2 = words[i], words[i +1]
            min_len = min(len(w1), len(w2))
            if w1[:min_len] == w2[:min_len] and len(w1) > len(w2):
                return ""

            
            for j in range(min_len):
                if w1[j] != w2[j]:
                    if w2[j] not in graph[w1[j]]: 
                        graph[w1[j]].add(w2[j])
                        indegree[w2[j]] += 1
                    break


        q = deque()
        for (j, v) in indegree.items():
            if v == 0:
                q.append(j)

        res = []

        while q:
            curr = q.popleft()
            res.append(curr)
            for c in graph[curr]:
                indegree[c] -= 1
                if indegree[c] == 0:
                    q.append(c)
        if len(indegree) != len(res):return ""
        return "".join(res)



        