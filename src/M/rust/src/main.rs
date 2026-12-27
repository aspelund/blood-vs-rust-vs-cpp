mod fixture;
mod workloads;

use std::error::Error;
use std::io::{self, Write};
use std::{env, fs};

use fixture::Fixture;
use workloads::{Event, run};

const USAGE: &str = "usage: bench FILE [trace | range LOW HIGH]";

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or(USAGE)?;
    let (trace, bounds) = match args.next() {
        None => (false, None),
        Some(arg) if arg == "trace" => (true, None),
        Some(arg) if arg == "range" => {
            let mut bound = || {
                args.next()
                    .ok_or(USAGE)?
                    .into_string()
                    .map_err(|_| USAGE)?
                    .parse::<i64>()
                    .map_err(|_| USAGE)
            };
            (false, Some(bound()?..=bound()?))
        }
        _ => return Err(USAGE.into()),
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let fixture = Fixture::parse(&fs::read(path)?)?;
    let mut events = Vec::new();
    let report = if trace {
        run(&fixture, bounds, |event| events.push(event))?
    } else {
        run(&fixture, bounds, |_| {})?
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
    if let Some(range) = report.range {
        writeln!(
            out,
            "range {} {} {}",
            range.count, range.checksum, range.nanos
        )?;
    }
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
