"""Choose on joint paper replay before generating alternate random fixtures."""
from statistics import median
import json
from pathlib import Path
import sys
rows=[json.loads(r) for r in Path('raw/selection.jsonl').read_text().splitlines()]
locked={}
for l in ['rust','cpp','blood']:
    d={}
    for phase in ('A','B','C1','C2'):
        name=phase+'/'+l
        values=[r['ns'] for r in rows if r['lane']==name]
        assert len(values)==21
        d[name]=[median(x) for x in zip(*values)]
    locked[l]=dict(metrics=[min(d,key=lambda k:d[k][i]) for i in range(8)],
                   suite=min(d,key=lambda k:sum(d[k])),
                   medians=d)
print(json.dumps(locked,indent=2))
