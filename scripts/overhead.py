"""Clock deltas (includes loop/call overhead) and sweep over repeat count."""
from data import *
import subprocess,os,json
if __name__=='__main__':
    p,h,_,*rest=generate('paper')
    for repeats in (1,3,10):
        Path('build',f'pass{repeats}').write_bytes(encode(p,h,repeats,[],[],[],[]))
    d=Path('build/clocks');d.mkdir(exist_ok=True)
    (d/'package.blood').write_text('Package { name: "tick" }\n')
    (d/'tick.blood').write_text("""namespace tick
pub fn main() -> u8 {
    provide { std.sys.Host } {
        let start = std.sys.Clock.now()
        let sink: u64 = 0
        for _ in 0..1000000 { sink ^= std.sys.Clock.now() }
        let dt = std.sys.Clock.now() - start
        std.sys.Stdio.eprintln("$dt $sink")
    }
    0
}
""")
    (d/'tick.cpp').write_text("""#include <chrono>
#include <cstdio>
int main(){using C=std::chrono::steady_clock;auto t=C::now();unsigned long long sink=0;
for(int i=0;i<1000000;i++)sink^=C::now().time_since_epoch().count();
printf("%llu %llu\\n",(unsigned long long)std::chrono::duration_cast<std::chrono::nanoseconds>(C::now()-t).count(),sink);}""")
    (d/'tick.rs').write_text("""fn main(){let t=std::time::Instant::now();let mut sink=0;
for _ in 0..1000000{sink^=t.elapsed().as_nanos();}println!("{} {}",t.elapsed().as_nanos(),sink);}""")
    for args in [['../lang/blood','build','--release','tick.main','-o','tickblood'],['c++','-std=c++20','-O3','tick.cpp','-o','tickcpp'],['rustc','-O','tick.rs','-o','tickrust']]:
        subprocess.run(args,cwd=d,check=True)
    with open('raw/clocks.txt','w') as f:
        for i in range(7):
            for l in ['blood','rust','cpp']:
                print(i,l,subprocess.check_output([d/('tick'+l)],text=True,stderr=subprocess.STDOUT).strip(),file=f)
