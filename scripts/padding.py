"""Post-review sensitivity check with identical text multiset and word order."""
import time,os,json,fcntl
from check import *
from analyze import paired,ci
lock=open('build/lock','w');fcntl.flock(lock,fcntl.LOCK_EX)
p,h,r,*_=generate('paper')
words=h.split()
n=h.count(b' ')
spread=b''.join(word+b' '*(((i+1)*n)//len(words)-(i*n)//len(words)) for i,word in enumerate(words))
assert spread.split()==words and len(spread)==len(h) and len(words)==84135
for name,hay in [('tail',h),('spread',spread)]:
    Path('build',name).write_bytes(encode(p,hay,r,[],[],[],[]))
lanes=['A/rust','B20','B/rust','B/cpp','B/blood','C2/rust','C2/blood','C2/cpp']
pairs=list(itertools.product(lanes,['tail','spread']))
rng=random.Random(277985)
ref={};times={p:[] for p in pairs}
with open('raw/padding.ndjson','x') as f:
    for block in range(15):
        rng.shuffle(pairs)
        for l,name in pairs:
            start=time.time()
            ns,out,_=parse(subprocess.check_output([exe(l),'build/'+name],text=True))
            assert out[0]==841350 and ref.setdefault(name,out)==out
            print(json.dumps(dict(lane=l,dataset=name,block=block,utc=start,load=os.getloadavg(),ns=ns,out=out)),file=f)
            times[l,name].append(ns[1]/1e6)
for l in lanes:
    a,b=times[l,'tail'],times[l,'spread']
    print(l,ci(a)[0],ci(b)[0],paired(b,a))
for name in ['tail','spread']:
    print(name,'Blood20 / A Rust',paired(times['B20',name],times['A/rust',name]))
    print(name,'C2 Blood / Rust',paired(times['C2/blood',name],times['C2/rust',name]))
