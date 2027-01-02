class Solution:
    def ladderLength(self, beginWord: str, endWord: str, wordList: List[str]) -> int:
        from collections import defaultdict
        from collections import deque

        graph = defaultdict(list)

        for word in wordList:
            wl = list(word)
            for i in range(len(word)):
                prev = wl[i]
                wl[i] = "*"
                graph["".join(wl)].append(word)
                wl[i] = prev
        
        q = deque()
        visited = set({beginWord})
        q.append((beginWord, 1))

        while q:
            w, cost = q.pop()
            if w == endWord:
                return cost

            
            wl = list(w)

            for i in range(len(w)):
                prev = wl[i]
                wl[i] = '*'
                for neigh in graph["".join(wl)]:
                    if neigh not in visited:
                        visited.add(neigh)
                        q.append((neigh ,cost + 1))
                wl[i] = prev
        return 0
        