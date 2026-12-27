"""Preserve original linker output disassembly, with function-level extraction."""
from pathlib import Path
import subprocess,gzip,hashlib
out=Path('results/asm');out.mkdir(parents=True,exist_ok=True)
manifest=open('env/artifacts.tsv','w')
print('name','binary_sha256','disassembly_sha256',sep='\t',file=manifest)
for name,path in ([(p+'-'+l,Path('src',p,l,'bench')) for p in ['A','B','C1','C2','M','M2'] for l in ['cpp','rust','blood']]+
                  [(p,Path('build',p)) for p in ['B20','B25','outlineblood','outlinecpp','outlinerust']]):
    a=subprocess.check_output(['otool','-tvV',path])
    (out/(name+'.s.gz')).write_bytes(gzip.compress(a,mtime=0))
    print(name,hashlib.sha256(path.read_bytes()).hexdigest(),hashlib.sha256(a).hexdigest(),sep='\t',file=manifest)
