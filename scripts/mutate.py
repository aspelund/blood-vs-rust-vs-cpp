"""One real source fault at a time. Kill only on observed divergence."""
from check import *
import os,shutil,tempfile
faults={
 'blood':[('src/matcher.blood','start: i + 1','start: i + 2'),('src/hash.blood','rotate_left(26)','rotate_left(25)'),('src/suite.blood','tree_remove(mut tree, key)','tree_get(tree, key)')],
 'rust':[('src/dfa.rs','start: end -','start: end + 1 -'),('src/hashes.rs','rotate_left(26)','rotate_left(25)'),('src/workloads.rs','tree.remove(*key)','tree.get(*key)')],
 'cpp':[('matcher.hpp','id, end -','id, end + 1 -'),('hashes.hpp','k, 26)','k, 25)'),('main.cpp','tree.remove(key)','tree.get(key)')]}
def copy(phase,l,d):
    shutil.copytree(Path('src',phase,l),d,dirs_exist_ok=True,ignore=shutil.ignore_patterns('bench','target','.blood','log','first-compile'))
def edit(path,old,new):
    s=path.read_text();assert s.count(old)==1,(path,old);path.write_text(s.replace(old,new))
def buildenv():return os.environ|dict(BLOOD=str(Path('build/lang/blood').resolve()),CARGO_NET_OFFLINE='true')
if __name__=='__main__':
    expected=Path('raw/lean.trace').read_text().splitlines()
    out,_=oracle(tiny,expected)
    for l,changes in faults.items():
        for file,old,new in changes:
            with tempfile.TemporaryDirectory(dir='build') as name:
                d=Path(name);copy('B',l,d);edit(d/file,old,new)
                subprocess.run(['./make.sh'],cwd=d,env=buildenv(),check=True)
                ns,got,tr=parse(subprocess.check_output([d/'bench','build/tiny','trace'],text=True))
                assert tr!=expected
                print(l,file,old,'=>',new,'count caught',got[0]!=out[0],'sinks caught',got!=out,'trace caught',next((x,y) for x,y in itertools.zip_longest(expected,tr) if x!=y))
