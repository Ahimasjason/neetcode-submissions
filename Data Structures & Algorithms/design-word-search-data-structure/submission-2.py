class WordDictionary:

    def __init__(self):
        from collections import defaultdict
        self.d = defaultdict(dict)

    def addWord(self, word: str) -> None:
        
        c = self.d
        for w in word:
            if w in c:
                c = c[w]
            else:
                c[w] = {}
                c = c[w]
        c['#'] = True


    def search(self, word: str) -> bool:
        
        def dfs(node, idx):
            if idx == len(word):
                return '#' in node

            if word[idx] == '.':
                for key,child in node.items():
                    if key != '#' and dfs(child, idx+1):
                        return True
                return False
            if word[idx] not in node:return False

            return dfs(node[word[idx]], idx + 1)
        return dfs(self.d, 0)

        
