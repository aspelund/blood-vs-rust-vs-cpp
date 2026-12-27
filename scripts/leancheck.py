"""Cross-check replayable Lean specification on small inputs plus maintenance."""
from check import *
import os,gzip
def record(c):
    pats,h,_,keys,pairs,gets,rems=c
    def strings(xs):
        yield len(xs)
        for b in xs:
            yield len(b)
            yield from b
    a=[*strings(pats),len(h),*h,*strings(keys),len(pairs)]
    for k,v in pairs:a.extend([k-MIN,v])
    for xs in (gets,rems):a.extend([len(xs),*(k-MIN for k in xs)])
    return ' '.join(map(str,a))+'\n'
def cases():
    for c in corpus():
        if len(c[4])<=180:
            yield c if len(c[1])<40 else (c[0],c[1][:33],*c[2:])
    r=random.Random(92173)
    for _ in range(25):
        def word(n):return bytes(r.choices(range(3),k=n))
        yield [word(r.randint(1,7)) for j in range(9)],word(21),2,[r.randbytes(j) for j in range(32)],[(r.randint(-6,6),r.randint(1,M)) for j in range(22)],list(range(-7,8)),[3,3,7,-4]
def main():
    data=list(cases())
    model=subprocess.check_output(['lean','-DwarningAsError=true','--run','spec/Records.lean'],
        text=True,input=''.join(map(record,data)),env=os.environ|{'LEAN_PATH':str(Path('build').resolve())})
    Path('raw/records.txt.gz').write_bytes(gzip.compress(model.encode(),mtime=0))
    traces=model.split('.\n');assert traces.pop()==''
    n=0
    for i,(c,t) in enumerate(zip(data,traces,strict=True)):
        tr=t.splitlines();n+=len(tr)
        rec=[x for x in tr if not x.startswith('q ')]
        expected=oracle(c,rec)
        assert expected[1]==rec
        path=Path('build/lean-case');path.write_bytes(encode(*c))
        for phase in ('A','B','C1','C2','M','M2'):
            for l in ['rust','cpp','blood']:
                prog=exe(phase+'/'+l)
                got=parse(subprocess.check_output([prog,path,'trace'],text=True))[1:]
                assert got==expected,(i,prog)
                if phase.startswith('M'):
                    for q in tr[len(rec):]:
                        _,lo,hi,num,val=q.split()
                        got=subprocess.check_output([prog,path,'range',lo,hi],text=True)
                        assert f'range {num} {val} ' in got,(i,prog,q,got)
    print(len(data),'Lean fixtures',n,'records incl ranges, 18 implementations checked, 6 in range mode')
if __name__=='__main__':main()
