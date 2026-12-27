"""Release compile, one real arithmetic edit, and A→range deployment, serial."""
from mutate import *
import time,json,re,fcntl
langs=['cpp','rust','blood']
def sources(phase,l):
    d=Path('src',phase,l)
    return {f.relative_to(d):f.read_text() for p in (['src'] if l!='cpp' else ['.'])
            for f in (d/p).glob('*') if f.suffix in ('.rs','.blood','.cpp','.hpp')}
def diff(l):
    a=sources('A',l);b=sources('M',l)
    paths=set(a)|set(b);changes=[]
    import difflib
    for p in sorted(paths):
        s=a.get(p,'');v=b.get(p,'')
        if s==v:continue
        lines=list(difflib.unified_diff(s.splitlines(),v.splitlines()))
        changes.append([str(p),sum(x.startswith('+') for x in lines)-1,sum(x.startswith('-') for x in lines)-1])
    return changes
def measure(d,l,mode,block,delta):
    expected,trace=oracle(tiny,Path('raw/lean.trace').read_text().splitlines())
    expected[1]+=delta*sum(int(x.split()[2]) for x in trace if x.startswith('m '))*tiny[2]
    t=time.perf_counter_ns()
    run=subprocess.run(['/usr/bin/time','-l','./make.sh'],env=buildenv(),cwd=d,capture_output=True,text=True)
    mid=time.perf_counter_ns()
    if run.returncode:raise RuntimeError(run.stderr)
    _,out,lines=parse(subprocess.check_output([d/'bench','build/tiny','trace'],text=True))
    assert lines==trace and out==expected,(out,expected)
    stop=time.perf_counter_ns()
    if mode=='range':
        row=subprocess.check_output([d/'bench','build/tiny','range','-1','1'],text=True)
        assert any(x.startswith('range 1 18446744073709551589 ') for x in row.splitlines()),row
    end=time.perf_counter_ns()
    rss=int(re.search(r'(\d+)\s+maximum resident set size',run.stderr)[1])
    print(json.dumps(dict(lang=l,mode=mode,block=block,utc=time.time(),build=(mid-t)/1e6,
        tested=(stop-t)/1e6,including_new=(end-t)/1e6,rss=rss,log=run.stderr)),file=f,flush=True)
if __name__=='__main__':
    lock=open('build/lock','w');fcntl.flock(lock,fcntl.LOCK_EX)
    rng=random.Random(741)
    print(json.dumps({l:dict(changes=diff(l),lines={phase:sum(len(s.splitlines()) for s in sources(phase,l).values())
                  for phase in ('A','B','C1','C2','M')}) for l in langs},indent=2),file=open('raw/lines.json','w'))
    f=open('raw/build.jsonl','x')
    for b in range(5):
        with tempfile.TemporaryDirectory(dir='build') as name:
            for mode in ('clean','edit','restore','range'):
                rng.shuffle(langs)
                for l in langs:
                    d=Path(name,l)
                    if mode=='clean':copy('A',l,d)
                    delta=b+1 if mode=='edit' else 0
                    if mode in ('edit','restore'):
                        p=d/dict(cpp='main.cpp',rust='src/workloads.rs',blood='src/suite.blood')[l]
                        edit(p,'257' if delta else str(258+b),str(257+delta))
                    if mode=='range':
                        for p,s in sources('M',l).items():
                            if not (d/p).exists() or (d/p).read_text()!=s:(d/p).write_text(s)
                    measure(d,l,mode,b,delta)
                print(b,mode,flush=True)
