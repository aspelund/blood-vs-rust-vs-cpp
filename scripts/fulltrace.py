"""Compare complete large trace bytes, preserve digests instead of stdout volumes."""
import hashlib
from check import *
for name in ['paper','held','dna']:
    ref=None
    for lane in [p+'/'+l for p in ['A','B','C1','C2'] for l in ['rust','cpp','blood']]+['B20','B25']:
        data=subprocess.check_output([exe(lane),'build/'+name,'trace'])
        # ns and out come first or last depending on CLI buffering.
        if data.startswith(b'ns '):
            ns,out,events=data.split(b'\n',2)
        else:
            events,ns,out,emptyline=data.rsplit(b'\n',3)
            events+=b'\n'
        assert ns.startswith(b'ns ') and out.startswith(b'out ')
        if ref is None:ref=(events,out)
        assert ref==(events,out),(lane,name)
        print(name,lane,events.count(b'\n'),hashlib.sha256(events).hexdigest(),out.decode(),flush=True)
