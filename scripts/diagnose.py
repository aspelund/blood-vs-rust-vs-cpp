import os,re,json
from check import *
def allocation():
    subprocess.run(['cc','-dynamiclib','-O2','tests/alloc.c','-o','build/alloc.dylib'],check=True)
    with open('raw/alloc.jsonl','w') as f:
        for dataset in ['empty','paper']:
            for phase in ['A','B','C1','C2']:
                for lang in ['rust','cpp','blood']:
                    name=phase+'/'+lang
                    p=subprocess.run([exe(name),'build/'+dataset],capture_output=True,check=True,text=True,
                                     env=os.environ|{'DYLD_INSERT_LIBRARIES':str(Path('build/alloc.dylib').resolve())})
                    print(json.dumps(dict(name=name,dataset=dataset,out=parse(p.stdout)[1],log=p.stderr)),file=f)
def sanitize():
    for phase in ['A','B','C1','C2']:
        subprocess.run(['c++','-std=c++20','-O1','-g','-fno-omit-frame-pointer','-fsanitize=address,undefined','-fno-sanitize-recover=all',f'src/{phase}/cpp/main.cpp','-o','build/san'+phase],check=True)
        run(['san'+phase])
def stress():
    r=random.Random(30131)
    n=150000
    items=[(x,x+1) for x in range(n)]
    rems=list(range(n));r.shuffle(rems)
    pats=[bytes([i]) for i in range(256)]+[bytes(range(j)) for j in range(1,32)]
    for count in [114211,n]:
        c=(pats,bytes(range(256))*2,3,[b'']*9,items,rems[::4],rems[:count])
        path=Path('build/deep');path.write_bytes(encode(*c))
        ref=oracle(c,parse(subprocess.check_output([exe('A/rust'),path,'trace'],text=True))[2])
        for phase in ['A','B','C1','C2']:
            for lang in ['rust','cpp','blood']:
                l=phase+'/'+lang
                assert parse(subprocess.check_output([exe(l),path,'trace'],text=True))[1:]==ref,l
        print(n,count,'deep traces passed')
if __name__=='__main__':
    for action in sys.argv[1:]:globals()[action]()
