//! RFC 0180. Encode spaces and line feeds together, then restore the breaks.
use super::{Bits, Decoder, Encoder, hash, odds_tables, process};

pub(crate) fn encode<const CALIBRATED: bool, const LEAN: bool>(data: &[u8]) -> Vec<u8> {
    encode_with(data, process::<CALIBRATED, LEAN>)
}
pub(super) fn encode_with(data: &[u8], run: impl FnOnce(&mut Encoder, &mut [u8])) -> Vec<u8> {
    let mut coder = Encoder::new();
    let mut folded: Vec<u8> = data
        .iter()
        .map(|&b| if b == b'\n' { b' ' } else { b })
        .collect();
    run(&mut coder, &mut folded);
    separators(&mut coder, &mut folded, Some(data));
    coder.finish()
}
pub(crate) fn decode<const CALIBRATED: bool, const LEAN: bool>(
    payload: &[u8],
    size: usize,
) -> Result<Vec<u8>, &'static str> {
    decode_with(payload, size, process::<CALIBRATED, LEAN>)
}
pub(super) fn decode_with<'a>(
    payload: &'a [u8],
    size: usize,
    run: impl FnOnce(&mut Decoder<'a>, &mut [u8]),
) -> Result<Vec<u8>, &'static str> {
    let mut coder = Decoder::new(payload);
    let mut out = vec![0; size];
    run(&mut coder, &mut out);
    if out.contains(&b'\n') {
        return Err("line feed in folded data");
    }
    separators(&mut coder, &mut out, None);
    if coder.at > payload.len() * 8 + 30 {
        return Err("truncated line wrap payload");
    }
    Ok(out)
}

fn separators(raw: &mut impl Bits, data: &mut [u8], original: Option<&[u8]>) {
    let (log, inv) = odds_tables();
    let mut counts = vec![[0u16; 2]; 1 << 16];
    let mut weights = [[0i32; 16]; 65];
    let mut col = 0usize;
    let mut last = 0usize;
    let mut recent = 0usize;
    let mut h = 0usize; // Most recent restored bytes.
    for i in 0..data.len() {
        if data[i] == 32 {
            // The primary pass has already decoded the entire folded block.
            let next = &data[i + 1..];
            let n = next.iter().take(128).take_while(|&&v| v != 32).count();
            let first = next.first().copied().unwrap_or(0) as usize;
            let c = col.min(255);
            let stop = c + 1 + n;
            let keys = [
                0,
                h & 255,
                h & 65535,
                first,
                c,
                c / 4,
                n,
                stop,
                stop / 4,
                c * 256 + last,
                c * 256 + n,
                stop * 256 + last,
                recent & 31,
                (h & 255) * 256 + first,
                (last + 512 - stop) / 2,
            ];
            let mut x = [256i32; 16];
            let mut slots = [0usize; 15];
            for (p, k) in keys.into_iter().enumerate() {
                let u = hash(k as u32 ^ (p as u32).wrapping_mul(0x9e3779b9)) as usize & 65535;
                slots[p] = u;
                let [a, b] = counts[u].map(usize::from);
                x[p + 1] = log[(4096 * a + 2048) / (a + b + 1)];
            }
            let group = 1 + c / 4;
            let mut dot = 0i64;
            for k in 0..16 {
                dot += x[k] as i64 * (weights[0][k] + weights[group][k]) as i64;
            }
            let q = inv[((dot >> 16) + 3072).clamp(0, 6144) as usize];
            let bit = raw.bit(&mut { q }, original.is_some_and(|src| src[i] == 10));
            if bit {
                data[i] = 10;
            }
            for u in slots {
                let c = &mut counts[u];
                c[bit as usize] += 1;
                if c[bit as usize] > 1023 {
                    *c = c.map(|v| (v + 1) / 2);
                }
            }
            let err = if bit { 0 } else { 4096 } - q as i32;
            for id in [0, group] {
                for k in 0..16 {
                    let w = &mut weights[id][k];
                    *w = (*w + err * x[k] / 32768).clamp(-262144, 262144);
                }
            }
            recent = (recent << 1) | bit as usize;
        }
        if data[i] == 10 {
            last = col.min(255);
            col = 0;
        } else {
            col += 1;
        }
        h = (h << 8) | data[i] as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_vector_and_invalid_primary() {
        let v = [
            0x61, 0x1f, 0x53, 0xe4, 0x48, 0xb0, 0xd5, 0x6e, 0xa8, 0x04, 0x38,
        ];
        let input = b"a\n  b\n\xff a ";
        assert_eq!(decode::<false, false>(&v, input.len()).unwrap(), input);
        assert!(decode::<false, false>(&v[..4], input.len()).is_err());
        assert_eq!(
            decode::<false, false>(&super::super::encode::<false, false>(b"\n"), 1),
            Err("line feed in folded data")
        );
    }
    #[test]
    fn long_columns_and_adjacent_separators() {
        let mut data = b"\n \n\r\n".repeat(4096);
        data.extend([b'a'; 512]);
        data.push(32);
        data.extend([0xff; 256]);
        data.push(10);
        data.extend(0..=255);
        assert_eq!(
            decode::<false, false>(&encode::<false, false>(&data), data.len()).unwrap(),
            data
        );
    }
}
