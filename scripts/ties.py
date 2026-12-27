"""Reverse duplicate insertion precedence without changing any match value."""
from mutate import *
variants={
 'rust':('src/dfa.rs','dfa.outputs[state].push(id as u32);','dfa.outputs[state].insert(0,id as u32);'),
 'cpp':('matcher.hpp','outputs[state].push_back(id);','outputs[state].insert(outputs[state].begin(),id);'),
 'blood':('src/matcher.blood','d.outputs[state.to_u64()].push(id.to_u32())','d.outputs[state.to_u64()].insert(0,id.to_u32()) ?? ()')}
expected=Path('raw/lean.trace').read_text().splitlines()
out,_=oracle(tiny,expected)
for l,(file,old,new) in variants.items():
    with tempfile.TemporaryDirectory(dir='build') as name:
        d=Path(name);copy('B',l,d);edit(d/file,old,new)
        subprocess.run(['./make.sh'],cwd=d,env=buildenv(),check=True)
        _,got,tr=parse(subprocess.check_output([d/'bench','build/tiny','trace'],text=True))
        assert tr!=expected and sorted(tr)==sorted(expected) and got==out
        assert parse(subprocess.check_output([d/'bench','build/tiny'],text=True))[1]==out
        print(l,'all sinks identical, trace caught',next((x,y) for x,y in zip(expected,tr) if x!=y))
