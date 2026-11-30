class PrefixTree:

    def __init__(self):
        from collections import defaultdict
        self.d = defaultdict(dict)
        

    def insert(self, word: str) -> None:
        c = self.d
        for w in word:
            if w in c:
                c = c[w]
            else:
                c[w] = {}
                c = c[w]
        c['#'] = True


    def search(self, word: str) -> bool:
        c = self.d
        for w in word:
            if w not in c:
                return False
            c = c[w]
        return '#' in c

    def startsWith(self, prefix: str) -> bool:
        c = self.d
        for w in prefix:
            if w not in c:
                return False
            c = c[w]
        return True
        

