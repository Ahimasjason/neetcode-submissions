class Solution:
    def minWindow(self, s: str, t: str) -> str:
        from collections import Counter
        from collections import defaultdict

        t_counter = Counter(t)
        have = 0
        state = defaultdict(int)
        lp = 0
        max_ptr = -1,-1
        for right in range(len(s)) :
            ch = s[right]
            state[ch] += 1

            if ch in t_counter and t_counter[ch] == state[ch]:
                have += 1

            while have == len(t_counter):
                
                curr_len = right - lp + 1
                left_chr = s[lp]
                state[left_chr] -= 1 
                
                if (-1,-1) == max_ptr or (max_ptr[1] - max_ptr[0] ) > curr_len:
                    max_ptr = lp, right + 1
                    
                if left_chr in t_counter and state[left_chr] < t_counter[left_chr]:
                    have -= 1
                
                lp += 1



        return "" if max_ptr == (-1,-1)  else s[max_ptr[0]:max_ptr[1]]


