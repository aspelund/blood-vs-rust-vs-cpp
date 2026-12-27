"""Out-of-sample alphabet and length-distribution sensitivity."""
from data import *
def write(name,c):
    data=encode(*c)
    Path('build',name).write_bytes(data)
    print(name,len(data),hashlib.sha256(data).hexdigest())
if __name__=='__main__':
    # Post-selection second holdout. Four letters, no forced matches, clustered signed keys.
    seed=int(sys.argv[1])
    rng=random.Random(seed)
    dna=lambda n:bytes(rng.choices(b'ACGT',k=n))
    patterns=[dna(rng.randint(4,15)) for _ in range(500)]
    hay=dna(1<<20)
    keys=[rng.randbytes(8+i%24) for i in range(10**6)]
    items=[(rng.randrange(-125000,125001),rng.randint(1,M)) for i in range(200000)]
    gets=[rng.randrange(-150000,150001) for i in range(200000)]
    removes=[rng.randrange(-150000,150001) for i in range(100000)]
    write('dna',(patterns,hay,10,keys,items,gets,removes))
    # Exactly the same set of keys. Only order varies.
    write("periodic",([],b"",1,keys,[],[],[]))
    rng.shuffle(keys)
    write('jumbled',([],b'',1,keys,[],[],[]))
    write('sorted',([],b'',1,sorted(keys,key=len),[],[],[]))
