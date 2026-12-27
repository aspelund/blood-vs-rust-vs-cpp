"""Process-level inference, standard library only. Never pool sessions."""
import math,statistics as st,csv,json,re,collections,itertools
from pathlib import Path
from functools import cache
root=Path('results')
names=['Build','Scan','aHash','FxHash','Insert','Get','Remove','Walk','All map','All stages','Process','RSS','Binary','Cycles','Instructions','IPC','Residual','Range']
units=['ms']*11+['MiB','KiB','M','M','per cycle','ms','ms']
def read(p):
    with open(p) as f:return [json.loads(l) for l in f]
@cache
def rank(n):
    # For an odd number of observations, P(resampled median <= x_(i))
    # is the upper binomial tail with success probability i/n.
    assert n%2==1
    for i in range(1,n+1):
        p=i/n
        if sum(math.comb(n,k)*p**k*(1-p)**(n-k) for k in range(n//2+1,n+1))>=.025:return i-1
def ci(seq):
    s=sorted(seq); k=rank(len(s))
    return [st.median(s),s[k],s[-1-k]]
def paired(x,y):
    if any(v==0 for v in y):return [None]*3
    return ci([v/w for v,w in zip(x,y,strict=True)])
def vals(r):
    times=[x/1e6 for x in r['ns']]
    def stat(key):return int(re.search(r'(\d+)\s+'+key,r['time_log'])[1])/1e6
    ins=stat('instructions retired');cycles=stat('cycles elapsed')
    return times+[sum(times[4:]),sum(times),r['wall']/1e6,r['rss']/2**20,r['size']/1024,cycles,ins,ins/cycles,r['wall']/1e6-sum(times)]+([r['range'][2]/1e6] if 'range' in r else [])
def collect():
    sessions={}
    for path in sorted(Path('raw').glob('*.jsonl')):
        if path.stem in ('alloc','build'):continue
        for r in read(path):
            assert path.stem==r['session']
            cells=sessions.setdefault((r['session'],r['name']),{})
            block=cells.setdefault(r['lane'],{})
            assert r['block'] not in block
            block[r['block']]=r
    return sessions
def write(name,rows):
    with (root/name).open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=rows[0].keys());writer.writeheader();writer.writerows(rows)
def analyze():
    root.mkdir(exist_ok=True)
    stats=[];ratios=[];conditions=[]
    allrows=collect()
    sinks={}
    for (session,data),lanes in allrows.items():
        n=len(next(iter(lanes.values())))
        series={};load=[];therm=set()
        for lane,blocks in sorted(lanes.items()):
            assert set(blocks)==set(range(n))
            seq=[blocks[b] for b in range(n)]
            for r in seq:
                assert sinks.setdefault(data,r['out'])==r['out'],(session,data,lane)
                load.append(r['load'][0]);therm.add(r['thermal'])
            record=dict(session=session,data=data,lane=lane,n=n)
            series[lane]=list(zip(*(vals(r) for r in seq)))
            for i,s in enumerate(series[lane]):
                m,lo,hi=ci(s)
                stats.append(dict(**record,metric=names[i],unit=units[i],median=m,low=lo,high=hi,
                                  mad=st.median(abs(v-m) for v in s),minimum=min(s),maximum=max(s)))
        conditions.append(dict(session=session,data=data,blocks=n,processes=len(load),min_load=min(load),max_load=max(load),thermal=sorted(therm)))
        for x,y in itertools.permutations(series,2):
            for i,(a,b) in enumerate(zip(series[x],series[y])):
                if i==16:continue
                center,lo,hi=paired(a,b)
                ratios.append(dict(session=session,data=data,lane=x,reference=y,metric=names[i],n=n,
                    paired=center,low=lo,high=hi,ratio_of_medians=st.median(a)/st.median(b) if st.median(b) else None))
    write('measurements.csv',stats);write('contrasts.csv',ratios)
    (root/'conditions.json').write_text(json.dumps(conditions,indent=2))
    (root/'sinks.json').write_text(json.dumps(sinks,indent=2))
    if Path('raw/build.jsonl').exists():
        rows=[]
        for (l,mode),g in itertools.groupby(sorted(read('raw/build.jsonl'),key=lambda r:(r['lang'],r['mode'])),key=lambda r:(r['lang'],r['mode'])):
            records=list(g)
            assert len(records)==5
            for key in ['build','tested','including_new','rss']:
                m,lo,hi=ci([r[key]/(2**20 if key=='rss' else 1) for r in records])
                rows.append(dict(lang=l,mode=mode,metric=key,median=m,low=lo,high=hi))
        write('build.csv',rows)
if __name__=='__main__':analyze()
