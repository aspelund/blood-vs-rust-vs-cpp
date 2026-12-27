"""Little-endian workload generator. Holdout is only generated after selection."""
import itertools, random, struct, sys, hashlib
from pathlib import Path
M=(1<<64)-1
MIN=-(1<<63)
MAX=(1<<63)-1
def encode(pats,hay,reps,keys,items,gets,rems):
    data=bytearray()
    def put(fmt,*v): data.extend(struct.pack('<'+fmt,*v))
    def seq(xs,fmt):
        put('I',len(xs))
        for x in xs:
            if fmt=='bytes':
                put('B',len(x)); data.extend(x)
            elif fmt=='qQ': put(fmt,*x)
            else: put(fmt,x)
    seq(pats,'bytes')
    put('I',len(hay)); data.extend(hay)
    put('I',reps)
    seq(keys,'bytes'); seq(items,'qQ'); seq(gets,'q'); seq(rems,'q')
    return data

tiny=([b'a',b'aa',b'a',b'ba'],b'baaa',2,[bytes(range(n)) for n in range(32)],
      [(MIN,M),(1,3),(-1,4),(1,7),(MAX,8),(0,9)], [4,1,-1,MIN], [0,0,1])
empty=([],b'',1,[],[],[],[])
sizes={'small':(32,8192,4096,1024,61),'paper':(500,1<<20,10**6,200000,620),
       'held':(500,1<<20,10**6,200000,783149),'large':(1500,4<<20,2000000,500000,17)}
def generate(name):
    if name in ('tiny','empty'):return globals()[name]
    p,h,k,n,seed=sizes['paper' if name=='sparse' else name]
    r=random.Random(seed)
    held=name=='held'
    # Out-of-sample, repetitive path-like tokens with common prefixes and a hot key set
    def word():
        if held:return r.choice([b'/usr/',b'/var/',b'/tmp/'])+r.randbytes(r.randint(1,6)).hex().encode()[:10]
        return bytes(r.choices(range(97,123),k=r.randint(4,15)))
    pats=[word() for _ in range(p)]
    hay=(b' '.join(r.choices(pats,k=h//7+1))[:h] if held else bytes(r.choices(range(97,123),k=h)))
    if name=='paper':
        # No pattern is a substring of any other. Nonletters isolate planted hits.
        pats=[]
        while len(pats)<p:
            x=word()
            if all(x not in y and y not in x for y in pats): pats.append(x)
        hay=b' '.join(r.choices(pats,k=84135))
        assert len(hay)<h
        hay+=b' '*(h-len(hay))
    keys=[r.randbytes(r.randint(8,31)) if not held else b'key:'+str(r.randrange(1000,100000000)).encode() for _ in range(k)]
    ids=[r.randrange(MIN,MAX+1) for _ in range(n)]
    if held: ids=[ids[r.randrange(256)] if i%2 else ids[i] for i in range(n)]
    items=[(x,r.randint(1,M)) for x in ids]
    queries=ids.copy();r.shuffle(queries)
    if held: queries[::4]=[r.randrange(MAX) for _ in queries[::4]]
    r.shuffle(ids)
    removes=ids[:n//2]
    if name=='paper':
        queries=queries[:44189]+[r.randrange(MIN,MAX) for _ in range(n-44189)]
        removes=ids[:20760]+[r.randrange(MIN,MAX) for _ in range(n//2-20760)]
        r.shuffle(queries); r.shuffle(removes)
    return pats,hay,10,keys,items,queries,removes
if __name__=='__main__':
    for name in sys.argv[1:]:
        data=encode(*generate(name))
        Path('build',name).write_bytes(data)
        print(name,len(data),hashlib.sha256(data).hexdigest(),flush=True)
