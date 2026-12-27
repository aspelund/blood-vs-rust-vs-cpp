import unittest,itertools,statistics
from analyze import ci,paired
from data import tiny,empty,encode
from check import oracle
class Test(unittest.TestCase):
    def test_exact_bootstrap(self):
        for n in (3,5,7):
            x=list(range(n))
            q=sorted(statistics.median(r) for r in itertools.product(x,repeat=n))
            i=int(.025*len(q))
            self.assertEqual(ci(x),[statistics.median(x),q[i],q[-1-i]])
    def test_paired(self):
        self.assertEqual(paired([2,4,10],[1,2,5]),[2,2,2])
        self.assertEqual(paired([1],[0]),[None]*3)
    def test_zero(self):
        self.assertEqual(oracle(empty,[]),([0]*9,[]))
        self.assertEqual(len(encode(*empty)),28)
    def test_count_only(self):
        pats,hay,reps,*_=tiny
        baseline=oracle((pats,hay,reps,[],[],[],[]),[])
        swapped=oracle(([pats[1],pats[0]]+pats[2:],hay,reps,[],[],[],[]),[])
        self.assertEqual(baseline[0][0],swapped[0][0])
        self.assertNotEqual(baseline[1],swapped[1])
if __name__=='__main__':unittest.main()
