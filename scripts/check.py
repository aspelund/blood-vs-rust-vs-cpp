"""Full, seedable record and reduction checks. Crate Rust is the large hash oracle."""
import itertools,random,subprocess,sys
from data import *
def exe(lane):
    return 'src/'+lane+'/bench' if '/' in lane else 'build/'+lane
def parse(text):
    lines=text.splitlines()
    def one(name,n):
        [row]=[x for x in lines if x.startswith(name+' ')]
        fields=list(map(int,row.split()[1:]))
        assert len(fields)==n and all(0<=x<=M for x in fields)
        return fields
    return one('ns',8),one('out',9),[x for x in lines if not x.startswith(('ns ','out '))]
def oracle(case,hashes):
    pats,hay,reps,keys,pairs,gets,rems=case
    tr=[]; out=[0]*9
    for end in range(1,len(hay)+1):
        for i,p in sorted(enumerate(pats),key=lambda x:-len(x[1])):
            if hay[:end].endswith(p):
                start=end-len(p);tr.append(f'm {i} {start} {end}')
                out[0]+=reps;out[1]+=reps*(i+257*start+65537*end)
    for idx,tag in enumerate('af',2):
        rows=[s for s in hashes if s.startswith(tag+' ')]
        assert len(rows)==len(keys)
        tr+=rows;out[idx]=sum(int(x.split()[1]) for x in rows)
    d={}
    for k,v in pairs:
        old=d.get(k,0);d[k]=v;tr.append(f'i {old}');out[4]+=old
    for k in gets:
        v=d.get(k,0);tr.append(f'g {v}');out[5]+=v
    for k in rems:
        v=d.pop(k,0);tr.append(f'r {v}');out[6]+=v
    for k,v in sorted(d.items()):
        tr.append(f'w {k} {v}');out[7]=((out[7]*31+k)*31+v)&M
    out[8]=len(d)
    return [x&M for x in out],tr
def corpus():
    yield tiny;yield empty
    words=[bytes(t) for i in range(1,4) for t in itertools.product([0,255],repeat=i)]
    for n in range(6):
        for h in itertools.product([0,255],repeat=n):
            yield words+[words[0]],bytes(h),2,[bytes(h)],[],[],[]
    r=random.Random(2317)
    for n in [1,2,31,32,63,64,65,127,128,255,1000,5000,18000]:
        for mode in ('asc','desc','random'):
            ids=list(range(-n//2,n//2))
            if mode=='desc': ids.reverse()
            if mode=='random':r.shuffle(ids)
            items=[(k,r.randint(1,M)) for k in ids+ids[::3]]
            queries=ids[::2]+[MIN,MAX]
            removes=ids.copy();r.shuffle(removes)
            if mode=='random':removes=removes[:n//2]
            yield ([r.randbytes(r.randint(1,8)) for _ in range(35)]+[b'a',b'aa',b'aaa'],
                b'a'*30+r.randbytes(100),3,[r.randbytes(r.randrange(32)) for _ in range(64)],
                items,queries,removes+removes[:5])
def run(lanes):
    path=Path(f'build/test-{__import__("os").getpid()}.bin')
    total=0
    for j,c in enumerate(corpus()):
        path.write_bytes(encode(*c))
        def trace(l):
            return parse(subprocess.check_output([exe(l),path,'trace'],text=True))[1:]
        ref=Path('raw/lean.trace').read_text().splitlines() if not j else trace('A/rust')[1]
        out,tr=oracle(c,ref)
        if not j:assert tr==ref
        for l in lanes:
            got,lines=trace(l)
            if lines!=tr:raise ValueError((l,j,next((i,x,y) for i,(x,y) in enumerate(itertools.zip_longest(lines,tr)) if x!=y)))
            assert got==out,(j,l,out,got)
            got=parse(subprocess.check_output([exe(l),path],text=True))[1]
            assert got==out,(j,l,out,got)
        total+=len(tr)
    print(lanes,j+1,'cases',total,'events each. trace + nontrace PASS')
if __name__=='__main__':run(sys.argv[1:])
