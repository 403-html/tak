//! RFC 0233. Single-block subset of the research FAST12 envelope.
use super::{Profile, decode, encode};
use std::io::Read;

const MAX: usize = 1 << 20;
const HEADER: usize = 28;

fn crc32(data: &[u8]) -> u32 {
    let table: [u32; 256] = std::array::from_fn(|i| {
        let mut v = i as u32;
        for _ in 0..8 {
            v = (v >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(v & 1));
        }
        v
    });
    !data
        .iter()
        .fold(!0u32, |v, &b| (v >> 8) ^ table[(v as u8 ^ b) as usize])
}

fn raster(data: &[u8], mixed: bool) -> Option<usize> {
    let data = &data[..data.len().min(512 << 10)];
    if data.len() <= 512 + 255 * 61 {
        return None;
    }
    let count = (data.len() - 512).div_ceil(61);
    let distance = |lag: usize| {
        (512..data.len())
            .step_by(61)
            .map(|i| (data[i] ^ data[i - lag]).count_ones() as usize)
            .sum::<usize>()
    };
    let adjacent = distance(1);
    let mut best = None;
    for lag in 8..=512 {
        let d = distance(lag);
        if d <= count && 4 * d < 3 * adjacent {
            // FAST12 only needs to know whether any lag qualifies.
            if !mixed {
                return Some(lag);
            }
            best = Some(best.map_or((d, lag), |pair: (usize, usize)| pair.min((d, lag))));
        }
    }
    best.map(|(_, lag)| lag)
}

fn select(data: &[u8], mixed: bool) -> &'static str {
    if let Some(lag) = raster(data, mixed) {
        return if mixed && lag <= 56 { "MS12" } else { "RBC1" };
    }
    let mut sizes = [0usize; 121];
    let mut n = 0;
    for line in data[..data.len().min(65536)].split_inclusive(|&b| b == b'\n') {
        if line.last() == Some(&b'\n') {
            n += 1;
            if line.len() <= 121 {
                sizes[line.len() - 1] += 1;
            }
        }
    }
    if n >= 64 && (40..=120).any(|w| 2 * sizes[w - 9..=w].iter().sum::<usize>() >= n) {
        "FW12"
    } else {
        "FC12"
    }
}

fn pack(data: &[u8], mode: &str) -> Result<Vec<u8>, &'static str> {
    if data.len() > MAX {
        return Err("oversized small input");
    }
    let mut stride = 0;
    let magic = match mode {
        "small-sort" => "TBR1",
        "small-columns" => {
            let sample = &data[..data.len().min(65536)];
            if let Some(lag) = raster(data, true) {
                stride = lag;
                "BC01"
            } else if !sample.is_empty()
                && 8 * sample.iter().filter(|&&b| b == 0).count() >= sample.len()
            {
                if data.len() < 65536 { "FC12" } else { "TCF9" }
            } else {
                "TBR1"
            }
        }
        _ => select(data, mode == "small-mix"),
    };
    let mut out = magic.as_bytes().to_vec();
    out.extend((data.len() as u64).to_le_bytes());
    if !data.is_empty() {
        let sorted;
        let grouped;
        let (source, method) = if stride != 0 {
            grouped = super::small_sort::columns(data, stride, false);
            (grouped.as_slice(), "TBR1")
        } else {
            (data, magic)
        };
        let (source, primary) = if matches!(method, "TBR1" | "TCF9") {
            let (bytes, index) = super::small_sort::sort(source);
            sorted = bytes;
            (sorted.as_slice(), index)
        } else {
            (source, 1)
        };
        let payload = encode(source, Profile::parse(method)?, None)?;
        if !(1..=2 * data.len() + 8).contains(&payload.len()) {
            return Err("invalid payload size");
        }
        for v in [
            data.len() as u32,
            primary,
            payload.len() as u32,
            crc32(data),
        ] {
            out.extend(v.to_le_bytes());
        }
        if stride != 0 {
            out.extend((stride as u16).to_le_bytes());
        }
        out.extend(payload);
    }
    Ok(out)
}

fn unpack(data: &[u8], limit: usize) -> Result<Vec<u8>, &'static str> {
    if data.len() < 12
        || !matches!(
            &data[..4],
            b"FC12" | b"FW12" | b"RBC1" | b"MS12" | b"TBR1" | b"TCF9" | b"BC01"
        )
    {
        return Err("invalid small header");
    }
    let size = u64::from_le_bytes(data[4..12].try_into().unwrap());
    if size > limit.min(MAX) as u64 {
        return Err("small output limit");
    }
    if size == 0 && data.len() == 12 && &data[..4] != b"BC01" {
        return Ok(Vec::new());
    }
    if size == 0 || data.len() < HEADER {
        return Err("invalid small extent");
    }
    let size = size as usize;
    let [len, marker, coded, crc] =
        [12, 16, 20, 24].map(|i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()));
    let sorted = matches!(&data[..4], b"TBR1" | b"TCF9" | b"BC01");
    let (stride, payload, method) = if &data[..4] == b"BC01" {
        if data.len() < HEADER + 2 {
            return Err("missing column stride");
        }
        let lag = u16::from_le_bytes([data[HEADER], data[HEADER + 1]]) as usize;
        if !(8..=512.min(size)).contains(&lag) {
            return Err("invalid column stride");
        }
        (lag, &data[HEADER + 2..], "TBR1")
    } else {
        (0, &data[HEADER..], std::str::from_utf8(&data[..4]).unwrap())
    };
    if len as usize != size
        || !(1..=len).contains(&marker)
        || (!sorted && marker != 1)
        || coded as usize != payload.len()
        || !(1..=2 * size + 8).contains(&payload.len())
    {
        return Err("invalid small block");
    }
    let profile = Profile::parse(method)?;
    let out = decode(payload, size, profile)?;
    let out = if sorted {
        super::small_sort::inverse(&out, marker as usize)?
    } else {
        out
    };
    let out = if stride != 0 {
        super::small_sort::columns(&out, stride, true)
    } else {
        out
    };
    if out.len() != size || crc32(&out) != crc {
        return Err("invalid small checksum");
    }
    Ok(out)
}

pub(super) fn run(
    path: &str,
    limit: Option<usize>,
    mode: &str,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let max = if limit.is_some() {
        2 * MAX + 10 + HEADER
    } else {
        MAX
    };
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(max as u64 + 1)
        .read_to_end(&mut data)?;
    if data.len() > max {
        return Err("oversized small frame".into());
    }
    Ok(match limit {
        Some(n) => unpack(&data, n)?,
        None => pack(&data, mode)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_boundaries() {
        let line = b"1234567890123456789012345678901\n";
        assert_eq!(select(&line.repeat(63), false), "FC12");
        assert_eq!(select(&line.repeat(64), false), "FW12");
        let raster: Vec<u8> = (0..=512 + 255 * 61).map(|i| (i % 16) as u8).collect();
        assert_eq!(select(&raster[..raster.len() - 1], false), "FC12");
        assert_eq!(select(&raster, false), "RBC1");
        assert_eq!(select(&raster, true), "MS12");
        for (lag, expected) in [(56, "MS12"), (57, "RBC1")] {
            let input: Vec<u8> = (0..20000).map(|i| (i % lag) as u8).collect();
            assert_eq!(select(&input, true), expected);
        }
        assert!(pack(&vec![0; MAX + 1], "small-pack").is_err());
    }

    #[test]
    fn sorted_frame_limits() {
        let data: Vec<_> = (0..17003).map(|i| (i % 13) as u8).collect();
        let frame = pack(&data, "small-columns").unwrap();
        assert_eq!(&frame[..4], b"BC01");
        assert_eq!(&frame[28..30], &[13, 0]);
        assert_eq!(unpack(&frame, data.len()).unwrap(), data);
        for n in [28, 29, 30, frame.len() - 1] {
            assert!(unpack(&frame[..n], MAX).is_err());
        }
        for lag in [0u16, 7, 513, u16::MAX] {
            let mut bad = frame.clone();
            bad[28..30].copy_from_slice(&lag.to_le_bytes());
            assert!(unpack(&bad, MAX).is_err());
        }
        for i in [16, 20, 24, 30] {
            let mut bad = frame.clone();
            bad[i] ^= 255;
            assert!(unpack(&bad, MAX).is_err());
        }
        for input in [&b""[..], b"x", b"banana"] {
            let frame = pack(input, "small-sort").unwrap();
            assert_eq!(unpack(&frame, input.len()).unwrap(), input);
        }
    }

    #[test]
    fn frame_limits_and_corruption() {
        assert_eq!(crc32(b"123456789"), 0xcbf43926);
        assert_eq!(pack(&[], "small-pack").unwrap(), b"FC12\0\0\0\0\0\0\0\0");
        assert_eq!(unpack(&pack(&[], "small-pack").unwrap(), 0).unwrap(), b"");
        let input = b"one native frame";
        let frame = pack(input, "small-pack").unwrap();
        assert_eq!(unpack(&frame, input.len()).unwrap(), input);
        assert!(unpack(&frame, input.len() - 1).is_err());
        for end in 0..frame.len() {
            assert!(unpack(&frame[..end], MAX).is_err());
        }
        for i in [0, 4, 11, 12, 16, 20, 24, 28] {
            let mut bad = frame.clone();
            bad[i] ^= 0xff;
            assert!(unpack(&bad, MAX).is_err());
        }
        let mut extra = frame;
        extra.push(0);
        assert!(unpack(&extra, MAX).is_err());
    }
}
