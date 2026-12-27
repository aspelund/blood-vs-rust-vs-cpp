"""Mechanism probe, NOT eligible for C. Move match materialization out of loop."""
from pathlib import Path
import subprocess,shutil
for lang in ['rust','cpp','blood']:
    path=Path('build')/('outline-'+lang)
    shutil.copytree(Path('src/B')/lang,path,ignore=shutil.ignore_patterns('bench','target','.blood','log'),dirs_exist_ok=True)
    file=path/{'rust':'src/dfa.rs','cpp':'matcher.hpp','blood':'src/matcher.blood'}[lang]
    s=file.read_text()
    if lang=='cpp':
        a=s.index('            for (Index id : outputs[state])')
        b=s.index('\n        }',a)
        s=s[:a]+'''            if (!outputs[state].empty()) emit(outputs[state],end,patterns,matches);
        }
    }

    __attribute__((noinline)) static void emit(const std::vector<Index>& ids, std::uint64_t end,
            const Patterns& patterns, std::vector<Match>& matches) {
'''+s[a:b].replace('outputs[state]','ids')+s[b+10:]
    elif lang=='rust':
        a=s.index('            for &id in &self.outputs[state]')
        b=s.index('\n        }',a)
        s=s[:a]+'''            let ids=&self.outputs[state];
            if !ids.is_empty() { Self::emit(ids,end,patterns,matches); }
        }
    }
    #[inline(never)]
    fn emit(ids:&[u32],end:u64,patterns:&[Vec<u8>],matches:&mut Vec<Match>) {
'''+s[a:b].replace('&self.outputs[state]','ids')+s[b+10:]
    else:
        a=s.index('        for raw in d.outputs[state]')
        b=s.index('\n    }',a)
        s=s[:a]+'''        if !d.outputs[state].is_empty() { emit(d.outputs[state],i,patterns,mut hits) }
    }
}
priv fn emit(ids: Vec<u32>, i: u64, patterns: Vec<Vec<u8>>, mut hits: Vec<Hit>) {
'''+s[a:b].replace('d.outputs[state]','ids')+s[b+6:]
    file.write_text(s)
    subprocess.run(['./make.sh'],cwd=path,check=True,env=__import__('os').environ|{'BLOOD':str(Path('build/lang/blood').resolve())})
    shutil.copy(path/'bench','build/outline'+lang)
