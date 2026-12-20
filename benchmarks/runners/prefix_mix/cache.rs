//! RFC 0255. Keep each four-bit context tree local for one nibble.
use super::{Bits, byte_class, fields, hash, odds_tables, states, wrap};

pub(in super::super) fn encode(data: &[u8], method: &str) -> Vec<u8> {
    match method {
        "MW23" => wrap::encode_with(data, predict::<true, false, 23, 2>),
        "CW11" => wrap::encode_with(data, predict::<true, false, 21, 2>),
        "TW17" => wrap::encode_with(data, predict::<true, false, 17, 2>),
        "AW18" => wrap::encode_with(data, predict::<true, false, 18, 8>),
        "CW10" => wrap::encode_with(data, predict::<true, false, 20, 2>),
        "TR17" => super::encode_with(data, predict::<true, true, 17, 2>),
        "AR18" => super::encode_with(data, predict::<true, true, 18, 8>),
        "CR10" => super::encode_with(data, predict::<true, true, 20, 2>),
        "MN23" => super::encode_with(data, predict::<true, false, 23, 2>),
        "TN17" => super::encode_with(data, predict::<true, false, 17, 2>),
        "AN18" => super::encode_with(data, predict::<true, false, 18, 8>),
        "CN10" => super::encode_with(data, predict::<true, false, 20, 2>),
        "CL10" => super::encode_with(data, predict::<false, false, 20, 2>),
        _ => unreachable!("internal cache method"),
    }
}
pub(in super::super) fn decode(
    payload: &[u8],
    size: usize,
    method: &str,
) -> Result<Vec<u8>, &'static str> {
    match method {
        "MW23" => wrap::decode_with(payload, size, predict::<true, false, 23, 2>),
        "CW11" => wrap::decode_with(payload, size, predict::<true, false, 21, 2>),
        "TW17" => wrap::decode_with(payload, size, predict::<true, false, 17, 2>),
        "AW18" => wrap::decode_with(payload, size, predict::<true, false, 18, 8>),
        "CW10" => wrap::decode_with(payload, size, predict::<true, false, 20, 2>),
        "TR17" => super::decode_with(payload, size, predict::<true, true, 17, 2>),
        "AR18" => super::decode_with(payload, size, predict::<true, true, 18, 8>),
        "CR10" => super::decode_with(payload, size, predict::<true, true, 20, 2>),
        "MN23" => super::decode_with(payload, size, predict::<true, false, 23, 2>),
        "TN17" => super::decode_with(payload, size, predict::<true, false, 17, 2>),
        "AN18" => super::decode_with(payload, size, predict::<true, false, 18, 8>),
        "CN10" => super::decode_with(payload, size, predict::<true, false, 20, 2>),
        "CL10" => super::decode_with(payload, size, predict::<false, false, 20, 2>),
        _ => Err("invalid cache method"),
    }
}

#[derive(Default, Copy, Clone)]
struct Tree {
    tag: u16,
    nodes: [u16; 15],
}
fn predict<const CAL: bool, const ROWS: bool, const POWER: usize, const WAYS: usize>(
    raw: &mut impl Bits,
    data: &mut [u8],
) {
    let (log, inv) = odds_tables();
    let states = states(&log, true);
    let mut table = vec![
        Tree::default();
        (data.len() * 8)
            .next_power_of_two()
            .clamp(16384, 1 << POWER)
    ];
    let mut cal = CAL.then(|| fields::Calibration::<false>::new(&inv));
    let mut weights = vec![[0i32; 24]; 1024];
    let mut older = 0u32;
    let mut matches = vec![0u32; 1 << 17];
    let (mut h, mut word, mut prior, mut classes) = (0u32, 0u32, 0u32, 0u32);
    let (mut copy, mut length) = (0usize, 0usize);
    let mut lag = 0;
    for pos in 0..data.len() {
        let f = h & 255;
        let e = h
            .wrapping_mul(317)
            .wrapping_add(data.get(pos.wrapping_sub(5)).copied().unwrap_or(0) as u32);
        let back = |d: usize| data.get(pos.wrapping_sub(d)).copied().unwrap_or(0) as u32;
        let binary = (0..4).any(|i| matches!((classes >> (i * 4)) & 15, 6 | 7));
        if ROWS && pos > 0 && pos % 4096 == 0 {
            lag = super::rows::stride(&data[..pos]);
        }
        let keys = if ROWS && lag > 0 {
            let [a, b, c, _, above, adjacent, triple, _] = super::rows::contexts(&data[..pos], lag);
            [
                0,
                f,
                h & 65535,
                h & 0xffffff,
                a,
                b,
                c,
                above,
                adjacent,
                triple,
            ]
        } else if binary {
            [
                0,
                f,
                h & 65535,
                h & 0xffffff,
                h,
                (h >> 8) & 255,
                h & 0xff00ff,
                back(4) * 256 + back(8),
                back(2) * 256 + back(4),
                back(8) * 256 + back(16),
            ]
        } else {
            [
                f,
                h & 65535,
                h & 0xffffff,
                h,
                e,
                word,
                word ^ prior.rotate_left(11),
                classes,
                word ^ older.rotate_left(9),
                e.wrapping_mul(317).wrapping_add(back(6)),
            ]
        };
        let slot = hash(h) as usize & (matches.len() - 1);
        if length == 0 {
            copy = matches[slot] as usize;
            if copy > 0 {
                while length < copy.min(64) && data[pos - length - 1] == data[copy - length - 1] {
                    length += 1;
                }
            }
        }
        matches[slot] = pos as u32;
        let mut active = length >= 4;
        // A match always starts before pos, even for overlapping copies.
        let candidate = if active { data[copy] } else { 0 };
        let mut prefix = 1usize;
        for high in [4, 0] {
            // All keys read the cache before this nibble changes any slot.
            let mut trees = [Tree::default(); 10];
            let mut ids = [0; 10];
            for (i, key) in keys.into_iter().enumerate() {
                let v = hash(
                    key.wrapping_mul(263).wrapping_add(prefix as u32)
                        ^ ((i as u32 + 1).wrapping_mul(0x9e3779b9)),
                );
                let idx = v as usize & (table.len() - 1);
                let tag = ((v >> 16) as u16) | 1;
                // First matching tag wins. On a miss keep the first minimum in XOR order.
                let base = idx;
                let mut idx = base;
                for offset in 0..WAYS {
                    let k = base ^ offset;
                    if table[k].tag == tag {
                        idx = k;
                        break;
                    }
                    if states[table[k].nodes[0] as usize].cost
                        < states[table[idx].nodes[0] as usize].cost
                    {
                        idx = k;
                    }
                }
                trees[i] = if table[idx].tag == tag {
                    table[idx]
                } else {
                    Tree {
                        tag,
                        nodes: [0; 15],
                    }
                };
                ids[i] = idx;
            }
            for k in (0..4).rev() {
                let shift = high + k;
                let level = 1 << (3 - k);
                let j = level - 1 + (prefix & (level - 1));
                let mut x = [0i32; 24];
                let mut next = [[0u16; 2]; 10];
                let mut depth = 0;
                for i in 0..10 {
                    let id = trees[i].nodes[j];
                    let st = &states[id as usize];
                    next[i] = st.next;
                    x[2 * i] = st.odds as i32;
                    x[2 * i + 1] = st.pure as i32;
                    if i < 5 && id != 0 {
                        depth = i + 1;
                    }
                }
                x[20] = 256;
                let guess = candidate >> shift & 1;
                if active {
                    x[21] = if guess == 0 { 256 } else { -256 };
                    x[22] = x[21] * length.ilog2().min(12) as i32;
                }
                let indices = [
                    prefix,
                    256 + f as usize,
                    512 + depth * 16 + shift + 8 * usize::from(active),
                    768 + (classes as usize & 255),
                ];
                // Four clamped weights fit i32. Widen before multiplying.
                let mut dot = 0i64;
                for i in 0..24 {
                    dot += x[i] as i64
                        * (weights[indices[0]][i]
                            + weights[indices[1]][i]
                            + weights[indices[2]][i]
                            + weights[indices[3]][i]) as i64;
                }
                let q = inv[((dot >> 16) + 3072).clamp(0, 6144) as usize];
                let pred = cal
                    .as_mut()
                    .map_or(q, |c| c.predict(q, log[q as usize], indices, h & 65535));
                let bit = raw.bit(&mut { pred }, data[pos] & (1 << shift) != 0);
                if let Some(c) = &mut cal {
                    c.update(q, bit);
                }
                let err = if bit { 0 } else { 4096 } - q as i32;
                // Reuse the input vector. Bias negative products so that
                // shifting rounds toward zero, as signed division does.
                let bits = if pos < 16384 {
                    12
                } else if pos < 131072 {
                    13
                } else {
                    14
                };
                for v in &mut x {
                    let product = err * *v;
                    *v = (product + ((product >> 31) & ((1 << bits) - 1))) >> bits;
                }
                for row in indices {
                    for (a, b) in weights[row].iter_mut().zip(x) {
                        *a = (*a + b).clamp(-262144, 262144);
                    }
                }
                for i in 0..10 {
                    trees[i].nodes[j] = next[i][bit as usize];
                }
                active &= bit as u8 == guess;
                prefix = prefix * 2 + bit as usize;
            }
            // The last key wins if indices collide.
            for i in 0..10 {
                table[ids[i]] = trees[i];
            }
        }
        let b = prefix as u8;
        data[pos] = b;
        if active {
            copy += 1;
            length += 1;
        } else {
            length = 0;
        }
        h = (h << 8) | b as u32;
        classes = (classes << 4) | byte_class(b);
        if b.is_ascii_alphabetic() {
            word = word
                .wrapping_mul(263)
                .wrapping_add(b.to_ascii_lowercase() as u32);
        } else if word != 0 {
            older = prior;
            prior = word;
            word = 0;
        }
    }
}
