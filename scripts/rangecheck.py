from check import *
def verify(l):
    path=Path('build/range-'+l.split('/')[1])
    tests=0
    for i,c in enumerate(corpus()):
        if i not in (0,1,71,82,94,100,103):continue
        path.write_bytes(encode(*c))
        d=dict(c[4])
        for k in c[6]:d.pop(k,None)
        original=parse(subprocess.check_output([exe(l),path],text=True))[1]
        for lo,hi in [(MIN,MAX),(MIN,MIN),(MAX,MAX),(-5,5),(0,0),(7,-7),(-4000,0),(3,91)]:
            selected=[(k,v) for k,v in sorted(d.items()) if lo<=k<=hi]
            h=0
            for k,v in selected:h=((h*31+k)*31+v)&M
            r=subprocess.check_output([exe(l),path,'range',str(lo),str(hi)],text=True)
            assert parse(r)[1]==original
            [line]=[x for x in r.splitlines() if x.startswith('range ')]
            n,val,ns=map(int,line.split()[1:])
            assert (n,val)==(len(selected),h) and ns>=0,(l,i,lo,hi,n,val,len(selected),h)
            tests+=1
    print(l,tests,'inclusive range checks passed')
if __name__=='__main__':
    run(sys.argv[1:])
    for l in sys.argv[1:]:verify(l)
