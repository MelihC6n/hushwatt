//! Backup file: one `plan source original applied` line per limit in force.
use crate::engine::{Backup, Err, Source, Store};
use std::{fs, io, path::PathBuf};

pub fn dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(crate::APP)
}

pub fn code(e: io::Error) -> Err {
    e.raw_os_error().map_or(crate::engine::NOT_APPLIED, |c| c as u32)
}

/// Replaces the file in one step, so a crash leaves the old or the new one, never half.
pub fn write_atomic(path: &PathBuf, text: &str) -> io::Result<()> {
    use std::io::Write;
    if let Some(d) = path.parent() {
        fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, path)
}

pub struct FileStore(pub PathBuf);

impl Default for FileStore {
    fn default() -> Self {
        FileStore(dir().join("restore.txt"))
    }
}

fn parse(line: &str) -> Option<Backup> {
    let mut p = line.split_whitespace();
    let scheme = u128::from_str_radix(p.next()?, 16).ok()?;
    let source = match p.next()? {
        "ac" => Source::Ac,
        "dc" => Source::Dc,
        _ => return None,
    };
    Some(Backup { scheme, source, original: p.next()?.parse().ok()?, applied: p.next()?.parse().ok()? })
}

impl Store for FileStore {
    fn load(&self) -> Result<Vec<Backup>, Err> {
        match fs::read(&self.0) {
            // Lossy, so one damaged line can't block the others.
            Ok(b) => Ok(String::from_utf8_lossy(&b).lines().filter_map(parse).collect()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
            Err(e) => Err(code(e)),
        }
    }
    fn save(&mut self, b: &[Backup]) -> Result<(), Err> {
        let mut t = String::new();
        for x in b {
            let s = if x.source == Source::Ac { "ac" } else { "dc" };
            t += &format!("{:032x} {s} {} {}\n", x.scheme, x.original, x.applied);
        }
        write_atomic(&self.0, &t).map_err(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_bad_lines() {
        let p = std::env::temp_dir().join(format!("hushwatt-test-{}", std::process::id())).join("r.txt");
        let mut s = FileStore(p.clone());
        assert_eq!(s.load(), Ok(vec![]));
        let b = [Backup { scheme: 0x381b4222, source: Source::Dc, original: 0, applied: 3400 }];
        s.save(&b).unwrap();
        assert_eq!(s.load().unwrap(), b);
        fs::write(&p, b"junk\xff\n\n00 ac x 1\n1 ac 5 6\n").unwrap();
        assert_eq!(s.load().unwrap().len(), 1);
        fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}
