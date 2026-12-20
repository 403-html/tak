//! RFC 0233. Single-block subset of the research FAST12 envelope.
use super::{Profile, decode, encode};
use std::io::Read;

const MAX: usize = 1 << 20;
const MEDIUM: usize = 8 << 20;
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
    if regular_lines(data, false) {
        "FW12"
    } else {
        "FC12"
    }
}
fn regular_lines(data: &[u8], wide: bool) -> bool {
    let mut sizes = [0usize; 121];
    let mut n = 0;
    let mut total = 0;
    for line in data[..data.len().min(65536)].split_inclusive(|&b| b == b'\n') {
        if line.last() == Some(&b'\n') {
            n += 1;
            total += line.len();
            if line.len() <= 121 {
                sizes[line.len() - 1] += 1;
            }
        }
    }
    if n < 64 {
        return false;
    }
    if (40..=120).any(|w| 2 * sizes[w - 9..=w].iter().sum::<usize>() >= n) {
        return true;
    }
    // Count complete bytes in ten-length windows starting at 64 or more.
    wide && (73..=120).any(|w| {
        let bytes = (w - 9..=w).map(|i| (i + 1) * sizes[i]).sum::<usize>();
        5 * bytes >= 2 * total
    })
}

fn slim<const ENCODE: bool>(
    method: &str,
    raw: &mut impl super::Bits,
    data: &mut [u8],
    stride: usize,
) -> Result<(), &'static str> {
    use super::run_mix::slim;
    match method {
        "SM04" => slim::runs::<ENCODE, 12>(raw, data)?,
        "SL04" => slim::runs::<ENCODE, 6>(raw, data)?,
        "BIN1" => slim::binary(raw, data),
        "SP01" => slim::spatial(raw, data, stride),
        _ => return Err("unknown slim method"),
    }
    Ok(())
}

// RFC 0224. Scan the rest only if the sample is balanced.
fn medium_method(data: &[u8]) -> &'static str {
    let mut counts = [0usize; 256];
    for &b in &data[..65536] {
        counts[b as usize] += 1;
    }
    if counts.iter().filter(|&&n| n != 0).count() == 4
        && counts.iter().all(|n| *n == 0 || (8192..=24576).contains(n))
        && data[65536..].iter().all(|&b| counts[b as usize] != 0)
    {
        "QD12"
    } else if regular_lines(data, true) {
        "MW23"
    } else {
        "MN23"
    }
}

fn paired_lines(data: &[u8]) -> bool {
    let mut widths = [0usize; 121];
    let mut total = 0;
    for line in data[..65536].split_inclusive(|&b| b == 10) {
        if line.last() == Some(&10) {
            total += line.len();
            if line.len() <= 121 {
                widths[line.len() - 1] += line.len();
            }
        }
    }
    (73..=120).any(|w| 2 * widths[w - 9..=w].iter().sum::<usize>() > total)
        && data
            .split_inclusive(|&b| b == 10)
            .all(|line| !line.ends_with(b"\n") || line.ends_with(b"\r\n"))
}

fn restore_pairs(data: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    if data.len() + data.iter().filter(|&&b| b == 10).count() != size {
        return Err("invalid paired length");
    }
    let mut out = Vec::with_capacity(size);
    for &b in data {
        if b == 10 {
            out.push(13);
        }
        out.push(b);
    }
    Ok(out)
}

fn pack(data: &[u8], mode: &str) -> Result<Vec<u8>, &'static str> {
    let medium = matches!(mode, "small-medium" | "small-paired");
    if medium && data.len() <= MAX {
        return pack(data, "small-retain");
    }
    if data.len() > MAX && (!medium || data.len() > MEDIUM) {
        return Err("oversized small input");
    }
    let mut stride = 0;
    let fast = matches!(mode, "small-slim" | "small-mass");
    let magic = match mode {
        "small-medium" | "small-paired" => match medium_method(data) {
            "MW23" if mode == "small-paired" && paired_lines(data) => "MP23",
            other => other,
        },
        "small-cache" | "small-light" | "small-prose" | "small-retain" | "small-tiny"
        | "small-assoc" => match raster(data, true) {
            Some(8..=56) => "CR10",
            Some(lag) => {
                stride = lag;
                "SP01"
            }
            None if regular_lines(
                data,
                matches!(
                    mode,
                    "small-prose" | "small-retain" | "small-tiny" | "small-assoc"
                ),
            ) =>
            {
                if mode == "small-retain" && data.len() > 131072 {
                    "CW11"
                } else {
                    "CW10"
                }
            }
            None if mode == "small-light" => "CL10",
            None => "CN10",
        },
        "small-sort" => "TBR1",
        "small-columns" | "small-slim" | "small-mass" => {
            let sample = &data[..data.len().min(65536)];
            if let Some(lag) = raster(data, true) {
                stride = lag;
                if fast && lag > 56 { "SP01" } else { "BC01" }
            } else if !sample.is_empty()
                && 8 * sample.iter().filter(|&&b| b == 0).count() >= sample.len()
            {
                if fast {
                    "BIN1"
                } else if data.len() < 65536 {
                    "FC12"
                } else {
                    "TCF9"
                }
            } else {
                if mode == "small-mass" {
                    "SM04"
                } else if fast {
                    "SL04"
                } else {
                    "TBR1"
                }
            }
        }
        _ => select(data, mode == "small-mix"),
    };
    let magic = match (mode, magic) {
        ("small-tiny", "CN10") => "TN17",
        ("small-tiny", "CW10") => "TW17",
        ("small-tiny", "CR10") => "TR17",
        ("small-assoc", "CN10") => "AN18",
        ("small-assoc", "CW10") => "AW18",
        ("small-assoc", "CR10") => "AR18",
        _ => magic,
    };
    let mut out = magic.as_bytes().to_vec();
    out.extend((data.len() as u64).to_le_bytes());
    if !data.is_empty() {
        let sorted;
        let grouped;
        let (source, method) = if magic == "BC01" {
            grouped = super::small_sort::columns(data, stride, false);
            (grouped.as_slice(), "TBR1")
        } else {
            (data, magic)
        };
        let normalized;
        let (source, primary) = if magic == "MP23" {
            normalized = data
                .iter()
                .enumerate()
                .filter_map(|(i, &b)| (b != 13 || data.get(i + 1) != Some(&10)).then_some(b))
                .collect::<Vec<_>>();
            (normalized.as_slice(), normalized.len() as u32)
        } else if matches!(method, "TBR1" | "SM04" | "SL04" | "TCF9") {
            let (bytes, index) = super::small_sort::sort(source);
            sorted = bytes;
            (sorted.as_slice(), index)
        } else {
            (source, 1)
        };
        let payload = if magic == "MP23" {
            super::prefix_mix::cache::encode(source, "MW23")
        } else if matches!(
            method,
            "MN23"
                | "MW23"
                | "AN18"
                | "AW18"
                | "AR18"
                | "TN17"
                | "TW17"
                | "TR17"
                | "CN10"
                | "CW11"
                | "CW10"
                | "CR10"
                | "CL10"
        ) {
            super::prefix_mix::cache::encode(source, method)
        } else if matches!(method, "SM04" | "SL04" | "BIN1" | "SP01") {
            let mut coder = super::Encoder::new();
            slim::<true>(method, &mut coder, &mut source.to_vec(), stride)?;
            coder.finish()
        } else {
            encode(source, Profile::parse(method)?, None)?
        };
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
            b"MP23"
                | b"MN23"
                | b"MW23"
                | b"QD12"
                | b"AN18"
                | b"AW18"
                | b"AR18"
                | b"TN17"
                | b"TW17"
                | b"TR17"
                | b"CN10"
                | b"CL10"
                | b"CR10"
                | b"CW10"
                | b"CW11"
                | b"BIN1"
                | b"SP01"
                | b"FC12"
                | b"FW12"
                | b"RBC1"
                | b"MS12"
                | b"TBR1"
                | b"SM04"
                | b"SL04"
                | b"TCF9"
                | b"BC01"
        )
    {
        return Err("invalid small header");
    }
    let size = u64::from_le_bytes(data[4..12].try_into().unwrap());
    let medium = matches!(&data[..4], b"MP23" | b"MN23" | b"MW23" | b"QD12");
    let cap = if medium { MEDIUM } else { MAX };
    if (medium && size <= MAX as u64) || size > limit.min(cap) as u64 {
        return Err("small output limit");
    }
    let has_stride = matches!(&data[..4], b"SP01" | b"BC01");
    if size == 0 && data.len() == 12 && !has_stride {
        return Ok(Vec::new());
    }
    if size == 0 || data.len() < HEADER {
        return Err("invalid small extent");
    }
    let size = size as usize;
    let [len, marker, coded, crc] =
        [12, 16, 20, 24].map(|i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()));
    let sorted = matches!(&data[..4], b"TBR1" | b"SM04" | b"SL04" | b"TCF9" | b"BC01");
    let (stride, payload, method) = if has_stride {
        if data.len() < HEADER + 2 {
            return Err("missing column stride");
        }
        let lag = u16::from_le_bytes([data[HEADER], data[HEADER + 1]]) as usize;
        if !(8..=512.min(size)).contains(&lag) {
            return Err("invalid column stride");
        }
        (
            lag,
            &data[HEADER + 2..],
            if sorted { "TBR1" } else { "SP01" },
        )
    } else {
        (0, &data[HEADER..], std::str::from_utf8(&data[..4]).unwrap())
    };
    if len as usize != size
        || !(1..=len).contains(&marker)
        || (!sorted && method != "MP23" && marker != 1)
        || (method == "MP23" && (marker >= len || marker < len.div_ceil(2)))
        || coded as usize != payload.len()
        || !(1..=2 * size + 8).contains(&payload.len())
    {
        return Err("invalid small block");
    }
    let out = if method == "MP23" {
        restore_pairs(
            &super::prefix_mix::cache::decode(payload, marker as usize, "MW23")?,
            size,
        )?
    } else if matches!(
        method,
        "MN23"
            | "MW23"
            | "AN18"
            | "AW18"
            | "AR18"
            | "TN17"
            | "TW17"
            | "TR17"
            | "CN10"
            | "CW11"
            | "CW10"
            | "CR10"
            | "CL10"
    ) {
        super::prefix_mix::cache::decode(payload, size, method)?
    } else if matches!(method, "SM04" | "SL04" | "BIN1" | "SP01") {
        let mut coder = super::Decoder::new(payload);
        let mut out = vec![0; size];
        slim::<false>(method, &mut coder, &mut out, stride)?;
        if coder.at > payload.len() * 8 + 30 {
            return Err("truncated slim payload");
        }
        out
    } else {
        decode(payload, size, Profile::parse(method)?)?
    };
    let out = if sorted {
        super::small_sort::inverse(&out, marker as usize)?
    } else {
        out
    };
    let out = if stride != 0 && sorted {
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
        2 * MEDIUM + 10 + HEADER
    } else if matches!(mode, "small-medium" | "small-paired") {
        MEDIUM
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
    #[test]
    fn cache_routes_and_limits() {
        let mut seed = 7u32;
        let noise: Vec<u8> = (0..18000)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        let lines = [vec![b'a'; 45], vec![b'\n']].concat().repeat(70);
        let rows: Vec<_> = (0..20000).map(|i| (i % 13) as u8).collect();
        let wide: Vec<_> = (0..20000).map(|i| (i % 113) as u8).collect();
        for (mode, direct, folded, row) in [
            ("small-cache", b"CN10", b"CW10", b"CR10"),
            ("small-light", b"CL10", b"CW10", b"CR10"),
            ("small-tiny", b"TN17", b"TW17", b"TR17"),
            ("small-assoc", b"AN18", b"AW18", b"AR18"),
        ] {
            assert!(pack(&vec![0; MAX + 1], mode).is_err());
            for (id, data) in [
                (direct, &[][..]),
                (direct, &noise),
                (direct, &b"test repeated history ".repeat(512)),
                (folded, &lines),
                (row, &rows),
                (b"SP01", &wide),
            ] {
                let frame = pack(data, mode).unwrap();
                assert_eq!(&frame[..4], id);
                assert_eq!(unpack(&frame, data.len()).unwrap(), data);
                assert!(unpack(&frame[..frame.len() - 1], MAX).is_err());
                if !data.is_empty() {
                    assert!(unpack(&frame, data.len() - 1).is_err());
                    for i in [0, 4, 12, 16, 20, 24, if id == b"SP01" { 30 } else { 28 }] {
                        let mut bad = frame.clone();
                        bad[i] ^= 0xff;
                        assert!(unpack(&bad, MAX).is_err(), "{mode} {id:?} at {i}");
                    }
                }
            }
        }
    }

    #[test]
    fn only_uniform_paired_lines_can_drop_cr() {
        let line = [vec![b'a'; 72], vec![13, 10]].concat();
        let mut sample = line.repeat(1000);
        assert!(paired_lines(&sample));
        sample.push(10);
        assert!(!paired_lines(&sample));
        assert!(!paired_lines(&b"abc\r\n".repeat(14000)));
        assert_eq!(restore_pairs(b"\r\nx\n", 6).unwrap(), b"\r\r\nx\r\n");
        assert!(restore_pairs(b"x\n", 2).is_err());
        assert!(restore_pairs(b"x\n", 4).is_err());
        let mut frame = vec![0; 29];
        frame[..4].copy_from_slice(b"MP23");
        frame[4..12].copy_from_slice(&(MEDIUM as u64).to_le_bytes());
        frame[12..16].copy_from_slice(&(MEDIUM as u32).to_le_bytes());
        frame[20] = 1;
        for marker in [1, MEDIUM / 2 - 1, MEDIUM] {
            frame[16..20].copy_from_slice(&(marker as u32).to_le_bytes());
            assert_eq!(unpack(&frame, MEDIUM), Err("invalid small block"));
        }
    }

    #[test]
    fn medium_routes_and_limits() {
        let short = b"small file";
        assert_eq!(pack(short, "small-medium"), pack(short, "small-retain"));
        let mut data = b"abcd".repeat(MAX / 4 + 1);
        assert!(pack(&data, "small-retain").is_err());
        let frame = pack(&data, "small-medium").unwrap();
        assert_eq!(&frame[..4], b"QD12");
        assert_eq!(unpack(&frame, data.len()).unwrap(), data);
        assert!(unpack(&frame, MAX).is_err());
        assert!(unpack(&frame[..frame.len() - 1], MEDIUM).is_err());
        let mut bad = frame.clone();
        bad[28] = bad[29];
        assert!(unpack(&bad, MEDIUM).is_err());
        data[MAX] = b'e';
        assert_eq!(medium_method(&data), "MN23");
        let line = [vec![b'a'; 63], vec![b'\n']].concat();
        assert_eq!(medium_method(&line.repeat(MAX / 64 + 1)), "MW23");
        for magic in [b"MP23", b"MN23", b"MW23", b"QD12"] {
            for n in [0, MAX, MEDIUM + 1] {
                let mut header = frame.clone();
                header[..4].copy_from_slice(magic);
                header[4..12].copy_from_slice(&(n as u64).to_le_bytes());
                assert_eq!(unpack(&header, usize::MAX), Err("small output limit"));
            }
        }
        assert!(pack(&vec![0; MEDIUM + 1], "small-medium").is_err());
    }

    #[test]
    fn retained_tree_boundary_and_damage() {
        let mut seed = 41u32;
        let data: Vec<u8> = (0..=131072)
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if i % 64 == 63 {
                    b'\n'
                } else {
                    b'a' + (seed >> 24) as u8 % 26
                }
            })
            .collect();
        let short = pack(&data[..131072], "small-retain").unwrap();
        assert_eq!(&short[..4], b"CW10");
        let frame = pack(&data, "small-retain").unwrap();
        assert_eq!(&frame[..4], b"CW11");
        assert_eq!(unpack(&frame, data.len()).unwrap(), data);
        assert!(unpack(&frame, data.len() - 1).is_err());
        assert!(unpack(&frame[..frame.len() - 1], MAX).is_err());
        for i in [3, 16, 24, 28] {
            let mut bad = frame.clone();
            bad[i] ^= 1;
            assert!(unpack(&bad, MAX).is_err());
        }
    }

    #[test]
    fn wide_paragraphs_use_the_existing_folded_frame() {
        for (width, id) in [(53, b"CN10"), (63, b"CN10"), (64, b"CW10"), (78, b"CW10")] {
            let data = [vec![b'a'; width], b"\n.b\n.c\n".to_vec()]
                .concat()
                .repeat(32);
            let frame = pack(&data, "small-prose").unwrap();
            assert_eq!(&frame[..4], id);
            assert_eq!(unpack(&frame, MAX).unwrap(), data);
            assert_eq!(&pack(&data, "small-cache").unwrap()[..4], b"CN10");
        }
    }

    #[test]
    fn cache_decoder_vector() {
        let frame = [
            0x43, 0x4e, 0x31, 0x30, 14, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 1, 0, 0, 0, 13, 0, 0, 0,
            0xbf, 0x9a, 0x0d, 0x87, 0x62, 0x68, 0xf3, 0xce, 0xb2, 0x3a, 0xce, 0xec, 0x35, 0xad,
            0x49, 0x2b, 0x50,
        ];
        assert_eq!(unpack(&frame, 14).unwrap(), b"banana bandana");
    }

    #[test]
    fn mass_frames_are_distinct_and_bounded() {
        let text = b"as the sun sets on the water ".repeat(512);
        for data in [
            vec![],
            vec![255],
            text,
            (0..=255).cycle().take(9000).collect(),
        ] {
            let frame = pack(&data, "small-mass").unwrap();
            assert_eq!(&frame[..4], b"SM04");
            assert_eq!(unpack(&frame, data.len()).unwrap(), data);
            if data.len() > 1 {
                assert!(unpack(&frame, data.len() - 1).is_err());
                assert!(unpack(&frame[..frame.len() - 1], MAX).is_err());
                for i in [0, 12, 16, 20, 24, 28] {
                    let mut bad = frame.clone();
                    bad[i] ^= 0xff;
                    assert!(unpack(&bad, MAX).is_err());
                }
            }
        }
        let data = b"one two three four five ".repeat(100);
        let mut wrong = pack(&data, "small-mass").unwrap();
        wrong[..4].copy_from_slice(b"SL04");
        assert!(unpack(&wrong, MAX).is_err());
        assert!(pack(&vec![1; MAX + 1], "small-mass").is_err());
    }
    #[test]
    fn slim_routes_and_damage() {
        let cases = [
            (b"SL04", b"banana bandana".repeat(90)),
            (
                b"BIN1",
                (0..4096)
                    .map(|i| if i % 3 == 0 { 0 } else { i as u8 })
                    .collect(),
            ),
            (b"SP01", (0..20000).map(|i| (i % 113) as u8).collect()),
            (b"BC01", (0..20000).map(|i| (i % 16) as u8).collect()),
        ];
        for (id, data) in cases {
            let frame = pack(&data, "small-slim").unwrap();
            assert_eq!(&frame[..4], id);
            assert_eq!(unpack(&frame, data.len()).unwrap(), data);
            assert!(unpack(&frame, data.len() - 1).is_err());
            assert!(unpack(&frame[..frame.len() - 1], MAX).is_err());
            let mut bad = frame.clone();
            bad[24] ^= 1;
            assert!(unpack(&bad, MAX).is_err());
            if id == b"SP01" {
                assert!(unpack(&frame[..29], MAX).is_err());
                bad = frame.clone();
                bad[28..30].copy_from_slice(&1u16.to_le_bytes());
                assert!(unpack(&bad, MAX).is_err());
            }
            if matches!(id, b"BIN1" | b"SP01") {
                bad = frame.clone();
                bad[16..20].copy_from_slice(&2u32.to_le_bytes());
                assert!(unpack(&bad, MAX).is_err());
            }
        }
        for data in [vec![], vec![0], vec![1], vec![42; MAX]] {
            let frame = pack(&data, "small-slim").unwrap();
            assert_eq!(unpack(&frame, MAX).unwrap(), data);
        }
    }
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
