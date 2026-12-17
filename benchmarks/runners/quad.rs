//! RFC 0224. Four-symbol predictor for blocks through 8 MiB.
//! Q is divisible by 192. Even Q * (2^23 + 4) * (2^23 + 128)
//! fits in u64, as do the copy estimator and bit probability products.
use super::{Bits, Decoder, Encoder};
const Q: u64 = 3 * 65536;

fn model(raw: &mut impl Bits, data: &mut [u8], alphabet: &[u8]) {
    let mut short = vec![[1u32; 4]; 256];
    let mut long = vec![[0u32; 4]; 1 << 14];
    let mut recent = vec![0u32; 1 << 22];
    let mut success = [[1u64, 4, Q]; 33];
    let (mut history, mut length, mut copy) = (0usize, 0usize, 0usize);
    for pos in 0..data.len() {
        let a = &mut short[history & 255];
        let b = &mut long[history & 16383];
        let sa = u64::from(a.iter().sum::<u32>());
        let sb = u64::from(b.iter().sum::<u32>());
        let base: [u64; 4] = std::array::from_fn(|i| {
            (Q * (u64::from(b[i]) * sa + 128 * u64::from(a[i])) / (sa * (sb + 128))).max(1)
        });
        let entry = &mut recent[history & ((1 << 22) - 1)];
        if length == 0 && pos >= 11 && *entry != 0 {
            copy = *entry as usize;
            length = 11;
        }
        if pos >= 11 {
            *entry = pos as u32;
        }
        let guess = if length == 0 {
            4
        } else {
            alphabet.partition_point(|&x| x < data[copy])
        };
        // Estimate chance agreement from the base probability of each past guess.
        let count = &mut success[length.min(32)];
        let [hit, total, expected] = *count;
        let denom = (total * (Q * 63 / 64)).saturating_sub(expected);
        let w = if length == 0 || denom == 0 {
            0
        } else {
            ((hit * Q).saturating_sub(expected) * Q / denom).min(Q)
        };
        let emit = |i: usize| if i == guess { Q * 63 / 64 } else { Q / 192 };
        let p: [u64; 4] = std::array::from_fn(|i| (Q - w) * base[i] + w * emit(i));
        let mut idx = 0;
        for n in [2, 1] {
            let left = p[idx..idx + n].iter().sum::<u64>();
            let total = left + p[idx + n..idx + 2 * n].iter().sum::<u64>();
            let mut freq = ((4096 * left + total / 2) / total).clamp(1, 4095) as u16;
            if raw.bit(&mut freq, data[pos] >= alphabet[idx + n]) {
                idx += n;
            }
        }
        data[pos] = alphabet[idx];
        if length != 0 {
            count[0] += u64::from(idx == guess);
            count[1] += 1;
            count[2] += base[guess];
            if idx == guess {
                copy += 1;
                length += 1;
            } else {
                length = 0;
            }
        }
        a[idx] += 1;
        b[idx] += 1;
        history = (history << 2) | idx;
    }
}
pub(super) fn encode(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut seen = [false; 256];
    for &x in data {
        seen[x as usize] = true;
    }
    let mut alphabet: Vec<_> = (0..=255u8).filter(|&x| seen[x as usize]).collect();
    if alphabet.len() != 4 {
        return Err("expected four symbols");
    }
    let mut coder = Encoder::new();
    model(&mut coder, &mut data.to_vec(), &alphabet);
    alphabet.extend(coder.finish());
    Ok(alphabet)
}
pub(super) fn decode(data: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    if data.len() < 5 || data[..4].windows(2).any(|p| p[0] >= p[1]) {
        return Err("invalid alphabet");
    }
    let mut coder = Decoder::new(&data[4..]);
    let mut out = vec![0; size];
    model(&mut coder, &mut out, &data[..4]);
    if coder.at > (data.len() - 4) * 8 + 30 {
        return Err("truncated");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_symbol_vector() {
        let input = b"abcdabcdabcdabcdabcdabcdabcdaabbccdd";
        let coded = [
            0x61, 0x62, 0x63, 0x64, 0x22, 0xb5, 0x7b, 0x67, 0xb6, 0xd5, 0xc0,
        ];
        assert_eq!(encode(input).unwrap(), coded);
        assert_eq!(decode(&coded, input.len()).unwrap(), input);
        for n in 0..7 {
            assert!(decode(&coded[..n], input.len()).is_err());
        }
        assert!(decode(b"aabc1234", 12).is_err());
        assert!(decode(b"abdc1234", 12).is_err());
        assert!(encode(b"abc").is_err());
        assert!(encode(b"abcde").is_err());
    }

    #[test]
    fn overlapping_copy_and_breaks() {
        let mut input = [255, 0, 23, 128].repeat(16384);
        for pos in (100..input.len()).step_by(107) {
            input[pos] = 0;
        }
        let coded = encode(&input).unwrap();
        assert_eq!(decode(&coded, input.len()).unwrap(), input);
    }
}
