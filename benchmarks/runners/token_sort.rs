//! RFC 0287. Single-pass expansion of a bounded, nonrecursive dictionary.
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LIMIT: u64 = 1_000_000_000;

// Each additional table advances a byte's contribution by eight zero bits.
struct Crc(u32, [[u32; 256]; 8]);
impl Crc {
    fn new() -> Self {
        let mut table = [[0u32; 256]; 8];
        for i in 0..256 {
            let mut x = i as u32;
            for row in &mut table {
                for _ in 0..8 {
                    x = (x >> 1) ^ if x & 1 != 0 { 0xedb88320 } else { 0 };
                }
                row[i] = x;
            }
        }
        Self(!0, table)
    }
    fn update(&mut self, data: &[u8]) {
        let mut chunks = data.chunks_exact(8);
        let t = &self.1;
        for c in &mut chunks {
            let x = self.0 ^ u32::from_le_bytes(c[..4].try_into().unwrap());
            self.0 = t[7][x as u8 as usize]
                ^ t[6][(x >> 8) as u8 as usize]
                ^ t[5][(x >> 16) as u8 as usize]
                ^ t[4][(x >> 24) as usize]
                ^ t[3][c[4] as usize]
                ^ t[2][c[5] as usize]
                ^ t[1][c[6] as usize]
                ^ t[0][c[7] as usize];
        }
        for &b in chunks.remainder() {
            self.0 = t[0][((self.0 as u8) ^ b) as usize] ^ (self.0 >> 8);
        }
    }
}

// Only 255 words are possible. Collisions always use full byte comparison.
type Words<'a> = Vec<Vec<(&'a [u8], u8)>>;
fn bucket(w: &[u8]) -> usize {
    (w.len() * 257 + w[0] as usize * 31 + w[1] as usize) & 4095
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
        }
        crc.update(&buf[..k]);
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
    let mut dict: Words = vec![vec![]; 4096];
    let mut header = Vec::from(*b"DH01");
    header.extend(n.to_le_bytes());
    header.extend((!crc.0).to_le_bytes());
    header.push(0);
    for ((w, _), b) in candidates.into_iter().zip(unused).take(255) {
        dict[bucket(w)].push((w, b));
        header[16] += 1;
        header.extend([b, w.len() as u8]);
        header.extend(w);
    }
    if header[16] == 0 {
        header.clear();
    }
    File::create_new(head)?.write_all(&header)?;
    let mut out = BufWriter::new(File::create_new(dst)?);
    let mut token = [0; 48];
    let mut len = 0;
    let mut check = Crc::new();
    let mut size = 0;
    let mut input = File::open(src)?;
    loop {
        let k = input.read(&mut buf)?;
        if k == 0 {
            break;
        }
        size += k as u64;
        if size > n {
            return Err("input grew".into());
        }
        check.update(&buf[..k]);
        for &b in &buf[..k] {
            if !occupied[b as usize] {
                return Err("input changed".into());
            }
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
    }
    emit(&mut out, &dict, &token, len)?;
    if size != n || check.0 != crc.0 {
        return Err("input changed".into());
    }
    out.flush()?;
    Ok(())
}
fn emit(out: &mut impl Write, dict: &Words<'_>, token: &[u8], len: usize) -> std::io::Result<()> {
    if len <= 48 {
        let word = &token[..len];
        if len >= 2 {
            for &(key, code) in &dict[bucket(word)] {
                if key == word {
                    return out.write_all(&[code]);
                }
            }
        }
        out.write_all(word)?;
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

fn flush_batch(
    batch: &mut Vec<u8>,
    remain: &mut u64,
    crc: &mut Crc,
    out: &mut impl Write,
) -> Result<()> {
    *remain = remain
        .checked_sub(batch.len() as u64)
        .ok_or("excess token output")?;
    crc.update(batch);
    out.write_all(batch)?;
    batch.clear();
    Ok(())
}

// RFC 0293. Read forward chunks from the recycled sorted block.
struct Joined {
    data: File,
    plan: BufReader<File>,
    left: u64,
    in_range: u64,
    length: u64,
}
impl Joined {
    fn open(src: &str, plan: &str, length: u64) -> Result<Self> {
        let data = File::open(src)?;
        let plan = File::open(plan)?;
        let entries = plan.metadata()?.len();
        let max_ranges = length / 32768 + length / 65536 + 1;
        if !(1..=LIMIT).contains(&length)
            || data.metadata()?.len() != length
            || entries == 0
            || entries % 8 != 0
            || entries / 8 > max_ranges
        {
            return Err("invalid fragment extent".into());
        }
        Ok(Self {
            data,
            plan: BufReader::new(plan),
            left: length,
            in_range: 0,
            length,
        })
    }
}
impl Read for Joined {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use std::io::{Error, ErrorKind};
        if buf.is_empty() {
            return Ok(0);
        }
        if self.in_range == 0 {
            if self.left == 0 {
                if self.plan.read(&mut [0])? != 0 {
                    return Err(ErrorKind::InvalidData.into());
                }
                return Ok(0);
            }
            let mut field = [0; 4];
            self.plan.read_exact(&mut field)?;
            let offset = u64::from(u32::from_le_bytes(field));
            self.plan.read_exact(&mut field)?;
            let len = u64::from(u32::from_le_bytes(field));
            if len == 0 || len > self.left || offset + len > self.length {
                return Err(Error::new(ErrorKind::InvalidData, "invalid fragment range"));
            }
            self.data.seek(SeekFrom::Start(offset))?;
            self.in_range = len;
        }
        let count = buf.len().min(self.in_range as usize);
        self.data.read_exact(&mut buf[..count])?;
        self.left -= count as u64;
        self.in_range -= count as u64;
        Ok(count)
    }
}

fn expand(
    d: Dictionary,
    mut input: impl Read,
    dst: impl Write,
    expected: Option<u32>,
) -> Result<()> {
    let mut out = BufWriter::new(dst);
    let mut crc = Crc::new();
    let mut inner = Crc::new();
    let mut remain = d.n;
    let mut buf = [0; 65536];
    let mut batch = Vec::with_capacity(buf.len() + 48);
    loop {
        let k = input.read(&mut buf)?;
        if k == 0 {
            break;
        }
        if expected.is_some() {
            inner.update(&buf[..k]);
        }
        for &c in &buf[..k] {
            if let Some(word) = &d.words[c as usize] {
                batch.extend_from_slice(word);
            } else {
                batch.push(c);
            }
            if batch.len() >= buf.len() {
                flush_batch(&mut batch, &mut remain, &mut crc, &mut out)?;
            }
        }
    }
    flush_batch(&mut batch, &mut remain, &mut crc, &mut out)?;
    if expected.is_some_and(|v| v != !inner.0) {
        return Err("inner checksum mismatch".into());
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
        [op, head, src, dst, limit] if op == "token-expand" => expand(
            dictionary(head, limit.parse()?)?,
            File::open(src)?,
            File::create_new(dst)?,
            None,
        ),
        [op, head, src, plan, limit, n, crc] if op == "token-join" => {
            let d = dictionary(head, limit.parse()?)?;
            let n = n.parse()?;
            if n > d.n {
                return Err("invalid inner length".into());
            }
            expand(
                d,
                Joined::open(src, plan, n)?,
                std::io::stdout().lock(),
                Some(crc.parse()?),
            )
        }
        _ => Err("invalid token arguments".into()),
    }
}
