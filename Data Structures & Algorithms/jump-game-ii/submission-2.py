class Solution:
    def jump(self, nums: List[int]) -> int:
        


        def dfs(idx, prev_cost, memo):
            if idx >= len(nums) - 1:return 0, True


            if idx in memo:
                return memo[idx]

            curr_cost  = float('inf')
            curr_res = False
            for num in range(nums[idx]):

                res = dfs(idx + num + 1, prev_cost + 1, memo)
                if res[1]:
                    curr_res = True
                    curr_cost = min(curr_cost, 1 + res[0])
            memo[idx] = curr_cost, curr_res
            return curr_cost , curr_res

        return dfs(0,0, {})[0]
            

