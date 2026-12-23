//! RFC 0287. Single-pass expansion of a bounded, nonrecursive dictionary.
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LIMIT: u64 = 1_000_000_000;

struct Crc(u32, [u32; 256]);
impl Crc {
    fn new() -> Self {
        Self(
            !0,
            std::array::from_fn(|i| {
                let mut x = i as u32;
                for _ in 0..8 {
                    x = (x >> 1) ^ if x & 1 != 0 { 0xedb88320 } else { 0 };
                }
                x
            }),
        )
    }
    fn update(&mut self, b: u8) {
        self.0 = self.1[((self.0 as u8) ^ b) as usize] ^ (self.0 >> 8);
    }
}

fn encode(src: &str, dst: &str, head: &str) -> Result<()> {
    let mut f = BufReader::new(File::open(src)?);
    let n = f.get_ref().metadata()?.len();
    if n == 0 || n > LIMIT {
        return Err("size".into());
    }
    let mut crc = Crc::new();
    let mut occupied = [false; 256];
    let mut sample = Vec::new();
    let mut buf = [0; 65536];
    loop {
        let k = f.read(&mut buf)?;
        if k == 0 {
            break;
        }
        sample.extend_from_slice(&buf[..k.min(2_000_000 - sample.len())]);
        for &b in &buf[..k] {
            occupied[b as usize] = true;
            crc.update(b);
        }
    }
    let mut counts = HashMap::<&[u8], usize>::new();
    for w in sample.split(|c| !c.is_ascii_alphanumeric()) {
        if (2..=48).contains(&w.len()) {
            *counts.entry(w).or_default() += 1;
        }
    }
    let mut candidates: Vec<_> = counts
        .into_iter()
        .filter(|(_, count)| *count >= 256)
        .collect();
    candidates
        .sort_unstable_by_key(|&(w, k)| (std::cmp::Reverse((w.len() - 1) * k - w.len() - 2), w));
    let unused = (0..=255u8).filter(|&b| !occupied[b as usize]);
    let mut dict = HashMap::new();
    let mut header = Vec::from(*b"DH01");
    header.extend(n.to_le_bytes());
    header.extend((!crc.0).to_le_bytes());
    header.push(0);
    for ((w, _), b) in candidates.into_iter().zip(unused).take(255) {
        dict.insert(w, b);
        header[16] += 1;
        header.extend([b, w.len() as u8]);
        header.extend(w);
    }
    if dict.is_empty() {
        header.clear();
    }
    File::create_new(head)?.write_all(&header)?;
    let mut out = BufWriter::new(File::create_new(dst)?);
    let mut token = [0; 48];
    let mut len = 0;
    let mut check = Crc::new();
    let mut size = 0;
    for b in BufReader::new(File::open(src)?).bytes() {
        let b = b?;
        size += 1;
        if size > n || !occupied[b as usize] {
            return Err("input changed".into());
        }
        check.update(b);
        if b.is_ascii_alphanumeric() {
            if len < 48 {
                token[len] = b;
            } else {
                if len == 48 {
                    out.write_all(&token)?;
                }
                out.write_all(&[b])?;
            }
            len += 1;
        } else {
            emit(&mut out, &dict, &token, len)?;
            len = 0;
            out.write_all(&[b])?;
        }
    }
    emit(&mut out, &dict, &token, len)?;
    if size != n || check.0 != crc.0 {
        return Err("input changed".into());
    }
    out.flush()?;
    Ok(())
}
fn emit(
    out: &mut impl Write,
    dict: &HashMap<&[u8], u8>,
    token: &[u8],
    len: usize,
) -> std::io::Result<()> {
    if len <= 48 {
        let word = &token[..len];
        if let Some(b) = dict.get(word) {
            out.write_all(&[*b])?;
        } else {
            out.write_all(word)?;
        }
    }
    Ok(())
}

struct Dictionary {
    n: u64,
    checksum: u32,
    words: [Option<Vec<u8>>; 256],
    offset: usize,
}

fn dictionary(path: &str, limit: u64) -> Result<Dictionary> {
    let mut src = BufReader::new(File::open(path)?);
    let mut magic = [0; 4];
    src.read_exact(&mut magic)?;
    let mut size = [0; 8];
    src.read_exact(&mut size)?;
    let mut crc = [0; 4];
    src.read_exact(&mut crc)?;
    let mut entries = [0];
    src.read_exact(&mut entries)?;
    let n = u64::from_le_bytes(size);
    if magic != *b"DH01" || n == 0 || n > limit.min(LIMIT) || entries[0] == 0 {
        return Err("invalid token header".into());
    }
    let mut words: [Option<Vec<u8>>; 256] = std::array::from_fn(|_| None);
    let mut offset = 17;
    for _ in 0..entries[0] {
        let mut pair = [0; 2];
        src.read_exact(&mut pair)?;
        let [code, len] = pair;
        if !(2..=48).contains(&len) || words[code as usize].is_some() {
            return Err("invalid token entry".into());
        }
        let mut word = vec![0; len as usize];
        src.read_exact(&mut word)?;
        if !word.iter().all(u8::is_ascii_alphanumeric) {
            return Err("invalid token spelling".into());
        }
        offset += 2 + word.len();
        words[code as usize] = Some(word);
    }
    Ok(Dictionary {
        n,
        words,
        offset,
        checksum: u32::from_le_bytes(crc),
    })
}

fn expand(head: &str, src: &str, dst: &str, limit: u64) -> Result<()> {
    let d = dictionary(head, limit)?;
    let mut out = BufWriter::new(File::create_new(dst)?);
    let mut crc = Crc::new();
    let mut remain = d.n;
    for byte in BufReader::new(File::open(src)?).bytes() {
        let c = byte?;
        let bytes = d.words[c as usize]
            .as_deref()
            .unwrap_or(std::slice::from_ref(&c));
        remain = remain
            .checked_sub(bytes.len() as u64)
            .ok_or("excess token output")?;
        for &b in bytes {
            crc.update(b);
        }
        out.write_all(bytes)?;
    }
    if remain != 0 || !crc.0 != d.checksum {
        return Err("token size or checksum mismatch".into());
    }
    out.flush()?;
    Ok(())
}

pub(super) fn run(args: &[String]) -> Result<()> {
    match args {
        [op, src, dst, head] if op == "token-encode" => encode(src, dst, head),
        [op, src, limit] if op == "token-header" => {
            let d = dictionary(src, limit.parse()?)?;
            println!("{} {}", d.offset, d.n);
            Ok(())
        }
        [op, head, src, dst, limit] if op == "token-expand" => {
            expand(head, src, dst, limit.parse()?)
        }
        _ => Err("invalid token arguments".into()),
    }
}
