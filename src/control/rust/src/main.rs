mod fixture;
mod workloads;

use std::error::Error;
use std::io::{self, Write};
use std::{env, fs};

use fixture::Fixture;
use workloads::{Event, run};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or("usage: bench FILE [trace]")?;
    let trace = match args.next() {
        None => false,
        Some(arg) if arg == "trace" && args.next().is_none() => true,
        _ => return Err("usage: bench FILE [trace]".into()),
    };
    let fresh = env::var("FRESH").as_deref() != Ok("0");
    let flat = env::var("FLAT").as_deref() == Ok("1");
    let fixture = Fixture::parse(&fs::read(path)?, flat)?;
    let mut events = Vec::new();
    let report = if trace {
        run(&fixture, fresh, |event| events.push(event))?
    } else {
        run(&fixture, fresh, |_| {})?
    };

    let mut out = io::BufWriter::new(io::stdout().lock());
    write!(out, "ns")?;
    for ns in report.nanos {
        write!(out, " {ns}")?;
    }
    write!(out, "\nout")?;
    for value in report.outputs {
        write!(out, " {value}")?;
    }
    writeln!(out)?;
    for event in events {
        match event {
            Event::Match(m) => writeln!(
                out,
                "m {} {} {}",
                m.pattern().as_usize(),
                m.start(),
                m.end()
            ),
            Event::AHash(hash) => writeln!(out, "a {hash}"),
            Event::FxHash(hash) => writeln!(out, "f {hash}"),
            Event::Insert(old) => writeln!(out, "i {old}"),
            Event::Get(value) => writeln!(out, "g {value}"),
            Event::Remove(old) => writeln!(out, "r {old}"),
            Event::Walk(key, value) => writeln!(out, "w {key} {value}"),
        }?;
    }
    out.flush()?;
    Ok(())
}
