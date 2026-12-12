//! RFC 0163. Small-file bit contexts.
use super::{Bits, Decoder, Encoder, run_mix::odds_tables};

// Each context contributes log odds and a sign for pure counts.
// The other inputs are a bias and two match features.
const K: usize = 20;
const N: usize = K * 2 + 3;
#[derive(Clone, Copy, Default)]
struct Tree {
    tag: u16,
    counts: [[u8; 2]; 15],
}
fn hash(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^ (h >> 16)
}
fn lookup(table: &mut [Tree], key: u32) -> usize {
    let mask = table.len() - 1;
    let i = key as usize & mask;
    let tag = (key.rotate_left(2) as u16 ^ (key >> 16) as u16) | 1;
    // A group of four adjacent entries shares a replacement policy.
    let mut best = i;
    let mut min = usize::MAX;
    for j in [i, i ^ 1, i ^ 2, i ^ 3] {
        let t = &table[j];
        if t.tag == tag {
            return j;
        }
        if t.tag == 0 {
            best = j;
            break;
        }
        let [a, b] = t.counts[0];
        let cost = a as usize + b as usize;
        if cost < min {
            min = cost;
            best = j;
        }
    }
    table[best] = Tree {
        tag,
        ..Tree::default()
    };
    best
}

fn process(raw: &mut impl Bits, data: &mut [u8]) {
    let (log, inv) = odds_tables();
    let mut table =
        vec![Tree::default(); (data.len() * 8).next_power_of_two().clamp(1 << 15, 1 << 22)];
    let mut weights = vec![[0i32; N]; 1024];
    let mut matches = vec![0usize; 1 << 19];
    let (mut h, mut classes, mut word, mut prior, mut older) = (0u32, 0u32, 0u32, 0u32, 0u32);
    let (mut copy, mut length) = (0usize, 0usize);
    let mut slots = [0; K];
    for pos in 0..data.len() {
        let f = h & 255;
        let pair = h & 65535;
        let mut a = h;
        let mut ext = [0; 4];
        for i in 5..=16 {
            a = a
                .wrapping_mul(317)
                .wrapping_add(data.get(pos.wrapping_sub(i)).copied().unwrap_or(0) as u32);
            match i {
                5 => ext[0] = a,
                6 => ext[1] = a,
                9 => ext[2] = a,
                16 => ext[3] = a,
                _ => (),
            }
        }
        let keys = [
            0,
            f,
            pair,
            h & 0xffffff,
            h,
            ext[0],
            ext[1],
            ext[2],
            ext[3],
            (h >> 8) & 255,
            h & 0xff00ff,
            h & 0xff0000ff,
            classes & 65535,
            classes,
            word,
            word ^ prior.rotate_left(11),
            prior ^ f,
            word ^ older.rotate_left(9),
            h & 0xe0e0e0e0,
            (classes & 0xffffff) ^ pair,
        ];
        let slot = hash(h) as usize & (matches.len() - 1);
        if length == 0 {
            copy = matches[slot];
            if copy > 0 {
                while length < copy.min(64) && data[pos - length - 1] == data[copy - length - 1] {
                    length += 1;
                }
            }
        }
        matches[slot] = pos;
        // Only the already restored prefix can supply a candidate byte.
        let mut active = length >= 4;
        let candidate = if active { data[copy] } else { 0 };
        let mut prefix = 1usize;
        for shift in (0..8).rev() {
            // A 15-node tree covers the next four binary decisions.
            if shift == 7 || shift == 3 {
                for (i, key) in keys.iter().enumerate() {
                    slots[i] = lookup(
                        &mut table,
                        hash(
                            key.wrapping_mul(263).wrapping_add(prefix as u32)
                                ^ ((i as u32 + 1).wrapping_mul(0x9e3779b9)),
                        ),
                    );
                }
            }
            let level = 1 << (3 - shift % 4);
            let j = level - 1 + (prefix & (level - 1));
            let mut x = [0i32; N];
            x[0] = 256;
            let mut depth = 0;
            for (i, &s) in slots.iter().enumerate() {
                let [u, v] = table[s].counts[j].map(usize::from);
                if u + v == 0 {
                    continue;
                }
                if i < 9 {
                    depth = i + 1;
                }
                x[1 + 2 * i] = log[(4096 * u + 2048) / (u + v + 1)];
                if u == 0 || v == 0 {
                    x[2 + 2 * i] = if u == 0 { -256 } else { 256 };
                }
            }
            let guess = (candidate >> shift) & 1;
            if active {
                let sign = if guess == 0 { 1 } else { -1 };
                x[N - 2] = sign * 256;
                x[N - 1] = sign * 256 * (length.ilog2().min(12) as i32);
            }
            let ids = [
                prefix,
                256 + f as usize,
                512 + depth * 16 + shift + 8 * usize::from(active),
                768 + ((classes as usize) & 255),
            ];
            let mut dot = 0i64;
            for id in ids {
                for (&w, &v) in weights[id].iter().zip(&x) {
                    dot += i64::from(w) * i64::from(v);
                }
            }
            let q = inv[((dot >> 16) + 3072).clamp(0, 6144) as usize];
            let bit = raw.bit(&mut { q }, (data[pos] >> shift) & 1 != 0);
            let err = if bit { 0 } else { 4096 } - i32::from(q);
            for id in ids {
                for (w, &v) in weights[id].iter_mut().zip(&x) {
                    *w = (*w + err * v / 16384).clamp(-262144, 262144);
                }
            }
            for &s in &slots {
                let row = &mut table[s].counts[j];
                let i = usize::from(bit);
                row[i] = row[i].saturating_add(1);
                if row[1 - i] > 5 {
                    row[1 - i] = 3 + row[1 - i] / 2;
                }
            }
            active &= u8::from(bit) == guess;
            prefix = prefix * 2 + usize::from(bit);
        }
        let b = prefix as u8;
        data[pos] = b;
        if active {
            copy += 1;
            length += 1;
        } else {
            length = 0;
        }
        h = (h << 8) | u32::from(b);
        let class = match b {
            b'a'..=b'z' => 1,
            b'A'..=b'Z' => 2,
            b'0'..=b'9' => 3,
            b' ' => 4,
            b'\n' => 5,
            0 => 6,
            128..=255 => 7,
            _ => 8,
        };
        classes = (classes << 4) | class;
        if b.is_ascii_alphabetic() {
            word = word
                .wrapping_mul(263)
                .wrapping_add(u32::from(b.to_ascii_lowercase()));
        } else if word != 0 {
            older = prior;
            prior = word;
            word = 0;
        }
    }
}
pub(super) fn encode(data: &[u8]) -> Vec<u8> {
    let mut coder = Encoder::new();
    process(&mut coder, &mut data.to_vec());
    coder.finish()
}
pub(super) fn decode(data: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    let mut coder = Decoder::new(data);
    let mut out = vec![0; size];
    process(&mut coder, &mut out);
    if coder.at > data.len() * 8 + 30 {
        return Err("truncated prefix payload");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_prefix_payload() {
        let payload = [
            0x54, 0x41, 0x1a, 0x64, 0xac, 0x46, 0x14, 0x80, 0x73, 0xb9, 0x28, 0x21, 0x1f, 0xa6,
            0xf3, 0x6e, 0xb7, 0x63, 0xd0,
        ];
        let source = b"TAK mix. TAK mix.\0\xff";
        assert_eq!(decode(&payload, source.len()).unwrap(), source);
        assert!(decode(&payload[..8], source.len()).is_err());
    }
    #[test]
    fn copy_overlap_and_hash_replacement() {
        let mut data = b"ab".repeat(8192);
        data.extend((0..65536).map(|i| hash(i) as u8));
        assert_eq!(decode(&encode(&data), data.len()).unwrap(), data);
        let mut table = [Tree::default(); 4];
        for i in 1..=4 {
            let j = lookup(&mut table, i << 17);
            table[j].counts[0] = [i as u8, 1];
        }
        let new = lookup(&mut table, 15 << 16);
        assert_eq!(table[new].counts[0], [0, 0]);
    }
}
