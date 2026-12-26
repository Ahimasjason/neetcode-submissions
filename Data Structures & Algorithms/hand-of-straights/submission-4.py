class Solution:
    def isNStraightHand(self, hand: List[int], groupSize: int) -> bool:
        
        TABLE = [0 for _ in range(10000 + 1)]


        for num in hand:
            TABLE[num] += 1



        if (len(hand) % groupSize) != 0: return False


        def next_non_0():

            for i in range(len(TABLE)):
                if TABLE[i] != 0:
                    return i
        for _ in range(len(hand) // groupSize):

            prev_idx = next_non_0()
            curr_size = 1
            TABLE[prev_idx] -= 1
            while curr_size < groupSize:
                if TABLE[prev_idx + 1] <= 0 :
                    return False
                TABLE[prev_idx + 1] -= 1    
                prev_idx += 1
                curr_size += 1


        return True