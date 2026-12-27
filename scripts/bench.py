import os,datetime,fcntl,statistics,time,json,re
from check import *
def thermal():
    return subprocess.check_output(['pmset','-g','therm'],text=True).strip()
def run(session,sets,lanes):
    lock=open('build/lock','w')
    fcntl.flock(lock,fcntl.LOCK_EX)
    rng=random.Random(277+sum(session.encode()))
    f=open(f'raw/{session}.jsonl','x')
    for item in sets.split(','):
        name,num=item.split('=')
        ref=None;range_ref=None
        values={l:[] for l in lanes}
        for block in range(int(num)):
            order=lanes.copy();rng.shuffle(order)
            state=thermal()
            for l in order:
                lane,*flags=l.split('+')
                env={k:v for k,v in os.environ.items() if k not in ('FRESH','BOXED','DESCEND','FLAT')}
                for flag in flags:env[flag.rstrip('0')]='0' if flag.endswith('0') else '1'
                lane,_,dataset=lane.partition('@')
                path=exe(lane)
                now=datetime.datetime.now(datetime.timezone.utc).isoformat()
                load=os.getloadavg()
                t=time.perf_counter_ns()
                args=['range',str(-(1<<61)),str(1<<61)] if session=='range' else []
                res=subprocess.run(['/usr/bin/time','-l',path,'build/'+(dataset or name)]+args,env=env,capture_output=True,text=True)
                wall=time.perf_counter_ns()-t
                if res.returncode:raise RuntimeError((l,res.stdout,res.stderr))
                ns,out,_=parse(res.stdout)
                if ref is None:ref=out
                rss=int(re.search(r'(\d+)\s+maximum resident set size',res.stderr)[1])
                row=dict(session=session,name=name,block=block,lane=l,utc=now,ns=ns,out=out,wall=wall,
                    rss=rss,size=os.stat(path).st_size,load=load,thermal=state,time_log=res.stderr)
                if args:
                    [line]=[x for x in res.stdout.splitlines() if x.startswith('range ')]
                    row['range']=list(map(int,line.split()[1:]))
                    if range_ref is None:range_ref=row['range'][:2]
                    assert row['range'][:2]==range_ref
                print(json.dumps(row),file=f,flush=True)
                assert out==ref,(name,l,ref,out)
                values[l].append(ns)
        for l,v in values.items():print(session,name,l,*[round(statistics.median(x)/1e6,4) for x in zip(*v)],flush=True)
if __name__=='__main__':run(sys.argv[1],sys.argv[2],sys.argv[3:])
