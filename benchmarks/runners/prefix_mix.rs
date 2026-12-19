//! RFC 0163. Small-file bit contexts.
pub(super) mod cache;
mod fields;
mod rows;
pub(super) mod wrap;
use super::{Bits, Decoder, Encoder, run_mix::odds_tables};

// Each context contributes log odds and a sign for pure counts.
// The other inputs are a bias and two match features.
const BASE: usize = 20;
// RFC 0165. Split each 12-bit state across a byte and a shared
// nibble. A byte-array tag keeps the whole tree aligned to one byte.
#[derive(Clone, Copy, Default)]
struct Tree {
    tag: [u8; 2],
    low: [u8; 15],
    high: [u8; 8],
}
impl Tree {
    fn get(&self, j: usize) -> usize {
        let hi = (self.high[j / 2] >> (4 * (j & 1))) & 15;
        self.low[j] as usize + 256 * hi as usize
    }
    fn set(&mut self, j: usize, id: u16) {
        self.low[j] = id as u8;
        let shift = 4 * (j & 1);
        let x = &mut self.high[j / 2];
        *x = (*x & !(15 << shift)) | (((id >> 8) as u8) << shift);
    }
}
struct State {
    next: [u16; 2],
    cost: u16,
    odds: i16,
    pure: i16,
}
// Breadth-first enumeration from [0, 0]. The closure has 3,988
// pairs for the original rule and 3,100 with RFC 0244 fading.
fn states(log: &[i32], fade: bool) -> Vec<State> {
    let mut index = vec![u16::MAX; 65536];
    let mut pairs = vec![[0u8; 2]];
    index[0] = 0;
    let mut result = Vec::new();
    while result.len() < pairs.len() {
        let pair = pairs[result.len()];
        let [u, v] = pair.map(usize::from);
        let next = std::array::from_fn(|i| {
            let mut row = pair;
            row[i] = row[i].saturating_add(1);
            if row[1 - i] > 5 {
                row[1 - i] = if fade {
                    5 + (row[1 - i] - 5) / 8
                } else {
                    3 + row[1 - i] / 2
                };
            }
            let id = &mut index[u16::from_le_bytes(row) as usize];
            if *id == u16::MAX {
                *id = pairs.len() as u16;
                pairs.push(row);
            }
            *id
        });
        result.push(State {
            next,
            cost: (u + v) as u16,
            odds: log[(4096 * u + 2048) / (u + v + 1)] as i16,
            pure: if u + v == 0 {
                0
            } else if u == 0 {
                -256
            } else if v == 0 {
                256
            } else {
                0
            },
        });
    }
    result
}
fn hash(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^ (h >> 16)
}
fn lookup<const HIGH_PRODUCT: bool>(table: &mut [Tree], key: u32, states: &[State]) -> usize {
    let i = if HIGH_PRODUCT {
        ((u64::from(key) * table.len() as u64) >> 32) as usize
    } else {
        key as usize & (table.len() - 1)
    };
    let tag = (key.rotate_left(2) as u16 ^ (key >> 16) as u16) | 1;
    let tag = tag.to_le_bytes();
    // A group of four adjacent entries shares a replacement policy.
    let mut best = i;
    let mut min = usize::MAX;
    for j in [i, i ^ 1, i ^ 2, i ^ 3] {
        let t = &table[j];
        if t.tag == tag {
            return j;
        }
        if t.tag == [0, 0] {
            best = j;
            break;
        }
        let cost = states[t.get(0)].cost as usize;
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

fn process<const CALIBRATED: bool, const LEAN: bool>(raw: &mut impl Bits, data: &mut [u8]) {
    if LEAN {
        predict::<false, CALIBRATED, 12, 27, false>(raw, data);
    } else if CALIBRATED {
        predict::<true, true, 28, 59, false>(raw, data);
    } else {
        predict::<false, false, 20, 43, false>(raw, data);
    }
}

fn predict<
    const FULL_FIELDS: bool,
    const CALIBRATED: bool,
    const K: usize,
    const N: usize,
    const ROWS: bool,
>(
    raw: &mut impl Bits,
    data: &mut [u8],
) {
    debug_assert_eq!(N, 2 * K + 3);
    let (log, inv) = odds_tables();
    let states = states(&log, K == 32);
    let mut fields = fields::Fields::default();
    let mut calibration = CALIBRATED.then(|| fields::Calibration::<FULL_FIELDS>::new(&inv));
    // RFC 0228 uses structural keys with the three-row calibrator.
    let compact = K == 11;
    let records = K == 18;
    let cap = if records {
        1 << 21
    } else if compact {
        1 << 22
    } else if FULL_FIELDS {
        1 << 23
    } else if CALIBRATED {
        // RFC 0205. High-product addressing permits a non-power-of-two cap.
        7 << 17
    } else if K == 12 {
        1 << 21
    } else {
        1 << 22
    };
    let mut table = vec![Tree::default(); (data.len() * 8).next_power_of_two().clamp(1 << 15, cap)];
    let mut weights = vec![[0i32; N]; 1024];
    // Direct blocks fit in a u32, including the 4 MiB MS12 block.
    let mut matches = vec![0u32; 1 << 19];
    let (mut h, mut classes, mut word, mut prior, mut older) = (0u32, 0u32, 0u32, 0u32, 0u32);
    let (mut copy, mut length) = (0usize, 0usize);
    let mut lag = 0;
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
        let mut keys = [0; K];
        let all = [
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
        // Class zero marks missing history. Classes six and seven are
        // NUL and high bytes. Both sides know the last four classes.
        let binary = K == 12 && (0..4).any(|j| matches!((classes >> (4 * j)) & 15, 6 | 7));
        if ROWS && pos > 0 && pos % 4096 == 0 {
            lag = rows::stride(&data[..pos]);
        }
        let contiguous = if lag != 0 {
            4
        } else if binary {
            5
        } else if compact {
            6
        } else if K == 12 {
            7
        } else {
            9
        };
        if records {
            // RFC 0231. Keep the two long orders for recurring record literals.
            let field = fields.keys(pair, word);
            keys.copy_from_slice(&[
                0, f, pair, all[3], h, ext[0], ext[1], ext[2], ext[3], classes, word, all[15],
                all[16], all[17], field[0], field[2], field[3], field[7],
            ]);
        } else if compact {
            // Six byte orders, four word histories and one punctuation key.
            let field = fields.keys(pair, word);
            keys.copy_from_slice(&[
                0, f, pair, all[3], h, ext[0], word, all[15], all[16], all[17], field[3],
            ]);
        } else if K == 12 {
            // RFC 0199 retains byte orders 0..=6 and five class/word contexts.
            for (dst, i) in keys
                .iter_mut()
                .zip([0, 1, 2, 3, 4, 5, 6, 12, 13, 14, 15, 19])
            {
                *dst = all[i];
            }
            if binary {
                // RFC 0201. Replace two long orders and two word keys.
                keys[5] = (h >> 8) & 255;
                keys[6] = h & 0xe0e0e0e0;
                keys[9] = h & 0xff00ff;
                keys[10] = h & 0xff0000ff;
            }
        } else {
            keys[..BASE].copy_from_slice(&all);
        }
        if FULL_FIELDS {
            keys[BASE..28].copy_from_slice(&fields.keys(pair, word));
            if K == 32 {
                // RFC 0244. Sample the preceding two bytes of each interleaved stream.
                let back =
                    |d: usize| u32::from(data.get(pos.wrapping_sub(d)).copied().unwrap_or(0));
                for (key, d) in keys[28..].iter_mut().zip([2, 4, 8, 16]) {
                    *key = (back(d) << 8) | back(2 * d);
                }
            }
        }
        if ROWS && lag != 0 {
            keys[4..12].copy_from_slice(&rows::contexts(&data[..pos], lag));
        }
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
        // Only the already restored prefix can supply a candidate byte.
        let mut active = length >= 4;
        let candidate = if active { data[copy] } else { 0 };
        let mut prefix = 1usize;
        for shift in (0..8).rev() {
            // A 15-node tree covers the next four binary decisions.
            if shift == 7 || shift == 3 {
                for (i, key) in keys.iter().enumerate() {
                    slots[i] = lookup::<CALIBRATED>(
                        &mut table,
                        hash(
                            key.wrapping_mul(263).wrapping_add(prefix as u32)
                                ^ ((i as u32 + 1).wrapping_mul(0x9e3779b9)),
                        ),
                        &states,
                    );
                }
            }
            let level = 1 << (3 - shift % 4);
            let j = level - 1 + (prefix & (level - 1));
            let mut x = [0i32; N];
            x[0] = 256;
            let mut depth = 0;
            for (i, &s) in slots.iter().enumerate() {
                let id = table[s].get(j);

                let st = &states[id];
                if i < contiguous && id != 0 {
                    depth = i + 1;
                }
                x[1 + 2 * i] = st.odds.into();
                x[2 + 2 * i] = st.pure.into();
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
            // Four clamped weights sum to at most 2^20 in magnitude.
            // Widen before multiplying so the reduction stays exact.
            let [a, b, c, d] = ids.map(|id| &weights[id]);
            let mut dot = 0i64;
            for k in 0..N {
                dot += i64::from(a[k] + b[k] + c[k] + d[k]) * i64::from(x[k]);
            }
            let q = inv[((dot >> 16) + 3072).clamp(0, 6144) as usize];
            let mut freq = match &mut calibration {
                Some(model) => model.predict(q, log[q as usize], ids, pair),
                None => q,
            };
            let bit = raw.bit(&mut freq, (data[pos] >> shift) & 1 != 0);
            if let Some(model) = &mut calibration {
                model.update(q, bit);
            }
            let err = if bit { 0 } else { 4096 } - i32::from(q);
            let divisor = match (K, pos) {
                (32, 0..16384) => 4096,
                (32, 16384..131072) => 8192,
                _ => 16384,
            };
            let delta = x.map(|v| err * v / divisor);
            for id in ids {
                for (w, &v) in weights[id].iter_mut().zip(&delta) {
                    *w = (*w + v).clamp(-262144, 262144);
                }
            }
            for &s in &slots {
                let tree = &mut table[s];
                tree.set(j, states[tree.get(j)].next[usize::from(bit)]);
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
        let class = byte_class(b);
        classes = (classes << 4) | class;
        if FULL_FIELDS || compact || records {
            fields.observe(b);
        }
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
pub(super) fn encode_rows<const CALLS: bool>(data: &[u8]) -> Vec<u8> {
    let mut coder = Encoder::new();
    let mut raw = data.to_vec();
    if CALLS {
        rows::convert_calls(&mut raw, false);
    }
    predict::<false, true, 12, 27, true>(&mut coder, &mut raw);
    coder.finish()
}
pub(super) fn decode_rows<const CALLS: bool>(
    data: &[u8],
    size: usize,
) -> Result<Vec<u8>, &'static str> {
    let mut coder = Decoder::new(data);
    let mut out = vec![0; size];
    predict::<false, true, 12, 27, true>(&mut coder, &mut out);
    if coder.at > data.len() * 8 + 30 {
        return Err("truncated prefix payload");
    }
    if CALLS {
        rows::convert_calls(&mut out, true);
    }
    Ok(out)
}

pub(super) fn encode<const CALIBRATED: bool, const LEAN: bool>(data: &[u8]) -> Vec<u8> {
    encode_with(data, process::<CALIBRATED, LEAN>)
}

pub(super) fn encode_lags(data: &[u8]) -> Vec<u8> {
    encode_with(data, predict::<true, true, 32, 67, false>)
}

pub(super) fn decode_lags(data: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    decode_with(data, size, predict::<true, true, 32, 67, false>)
}

pub(super) fn encode_records(data: &[u8]) -> Vec<u8> {
    encode_with(data, predict::<false, true, 18, 39, false>)
}

pub(super) fn decode_records(data: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    decode_with(data, size, predict::<false, true, 18, 39, false>)
}

pub(super) fn encode_compact(data: &[u8]) -> Vec<u8> {
    encode_with(data, predict::<false, true, 11, 25, false>)
}

fn encode_with(data: &[u8], run: impl FnOnce(&mut Encoder, &mut [u8])) -> Vec<u8> {
    let mut coder = Encoder::new();
    run(&mut coder, &mut data.to_vec());
    coder.finish()
}
pub(super) fn decode<const CALIBRATED: bool, const LEAN: bool>(
    data: &[u8],
    size: usize,
) -> Result<Vec<u8>, &'static str> {
    decode_with(data, size, process::<CALIBRATED, LEAN>)
}

pub(super) fn decode_compact(data: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    decode_with(data, size, predict::<false, true, 11, 25, false>)
}

fn decode_with<'a>(
    data: &'a [u8],
    size: usize,
    run: impl FnOnce(&mut Decoder<'a>, &mut [u8]),
) -> Result<Vec<u8>, &'static str> {
    let mut coder = Decoder::new(data);
    let mut out = vec![0; size];
    run(&mut coder, &mut out);
    if coder.at > data.len() * 8 + 30 {
        return Err("truncated prefix payload");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_vector() {
        let input = b"2026-01-03 INFO a=1; b=2\n2026-01-03 INFO a=1; b=3\n";
        let coded = [
            0x32, 0x2f, 0xe9, 0xfd, 0x09, 0xc6, 0x67, 0x3d, 0xb2, 0x58, 0xc8, 0xb8, 0x59, 0xe6,
            0x8b, 0x4b, 0xc9, 0x06, 0xec, 0x23, 0x92, 0x70, 0xfc, 0xb2, 0xaa, 0xd8, 0x0e, 0x38,
            0x19, 0xda, 0x92, 0x24, 0xb2, 0x1e, 0x04, 0xe3, 0xb2, 0x7b, 0x48, 0x92, 0xf0,
        ];
        assert_eq!(encode_records(input), coded);
        assert_eq!(decode_records(&coded, input.len()).unwrap(), input);
        assert!(decode_records(&coded[..10], input.len()).is_err());
    }

    #[test]
    fn compact_fields_vector() {
        let input = b"A: (field = 10)\nB: (field = 12)\nA: (field = 10)\n";
        let payload = [
            0x41, 0x3a, 0x89, 0x6c, 0xf2, 0xdd, 0xbe, 0xa0, 0xd5, 0x1b, 0x59, 0x64, 0x5a, 0x68,
            0x02, 0x3c, 0x3f, 0xf0, 0x05, 0x5d, 0x8b, 0x9c, 0x83, 0x06, 0x49, 0xed, 0x42, 0x33,
            0xaa, 0x49, 0xd3, 0x62, 0xa3, 0xa1, 0x6c, 0x0d, 0x90, 0xcd, 0xfb, 0xa0,
        ];
        assert_eq!(encode_compact(input), payload);
        assert_eq!(decode_compact(&payload, input.len()).unwrap(), input);
        assert!(decode_compact(&payload[..10], input.len()).is_err());
    }
    #[test]
    fn packed_nodes_preserve_neighbors() {
        assert_eq!(std::mem::size_of::<Tree>(), 25);
        let mut tree = Tree::default();
        for j in 0..15 {
            tree.set(j, 4095);
        }
        for j in 0..15 {
            for id in 0..4096 {
                tree.set(j, id);
                assert_eq!(tree.get(j), usize::from(id));
                for k in 0..15 {
                    if k != j {
                        assert_eq!(tree.get(k), 4095);
                    }
                }
            }
        }
    }

    #[test]
    fn lag_payload_vector() {
        let input = b"abc0123xyz000001abc0123xyz000002abc0123xyz000003";
        let payload = [
            0x61, 0x87, 0xc5, 0x3e, 0x44, 0xd6, 0x89, 0xe5, 0x20, 0x7, 0xd0, 0x19, 0xe7, 0x6b,
            0x7f, 0x4, 0x2c, 0x23, 0xc7, 0xdc, 0x2e, 0x10,
        ];
        assert_eq!(encode_lags(input), payload);
        assert_eq!(decode_lags(&payload, input.len()).unwrap(), input);
        assert!(decode_lags(&payload[..5], input.len()).is_err());
    }

    #[test]
    fn reachable_counts_match_direct_updates() {
        for fade in [false, true] {
            let log = odds_tables().0;
            let states = states(&log, fade);
            assert_eq!(states.len(), if fade { 3100 } else { 3988 });
            let mut counts = vec![None; states.len()];
            counts[0] = Some([0usize; 2]);
            for (i, state) in states.iter().enumerate() {
                let pair = counts[i].unwrap();
                let [u, v] = pair;
                assert_eq!(usize::from(state.cost), u + v);
                assert_eq!(i32::from(state.odds), log[(4096 * u + 2048) / (u + v + 1)]);
                assert_eq!(state.pure, 256 * (i16::from(v == 0) - i16::from(u == 0)));
                for bit in 0..2 {
                    let mut next = pair;
                    next[bit] = (next[bit] + 1).min(255);
                    let other = &mut next[1 - bit];
                    if *other >= 6 {
                        *other = if fade {
                            5 + (*other - 5) / 8
                        } else {
                            (*other + 6) / 2
                        };
                    }
                    let slot = &mut counts[usize::from(state.next[bit])];
                    assert_eq!(*slot.get_or_insert(next), next);
                }
            }
        }
    }

    #[test]
    fn fast_binary_history_vectors() {
        let input = b"abc\0xyz\xffabc\0xyz\xffabc\0xyz\xff\nabc xyz\n";
        let payload = [
            0x61, 0x61, 0xbd, 0x56, 0x3d, 0x2d, 0x5b, 0xec, 0x43, 0xee, 0x26, 0x66, 0xb8, 0xbb,
            0x71, 0x48, 0x49, 0xcd, 0x4d, 0xc0, 0xbf, 0xdf, 0x34, 0x81, 0x55, 0x5f, 0x30, 0xed,
        ];
        assert_eq!(decode::<true, true>(&payload, input.len()).unwrap(), input);
        assert_eq!(encode::<true, true>(input), payload);
        assert!(decode::<true, true>(&payload[..4], input.len()).is_err());
        let payload = [
            0x61, 0x61, 0xbd, 0x56, 0x3d, 0x2d, 0x5b, 0xec, 0x43, 0xee, 0x26, 0x66, 0xb8, 0xbb,
            0x71, 0x48, 0x49, 0xcd, 0x4d, 0xc0, 0xd8, 0x90, 0x6f, 0xf3, 0x81, 0xa6, 0xc5, 0x5f,
            0x80,
        ];
        assert_eq!(
            wrap::decode::<true, true>(&payload, input.len()).unwrap(),
            input
        );
        assert_eq!(wrap::encode::<true, true>(input), payload);
        assert!(wrap::decode::<true, true>(&payload[..4], input.len()).is_err());
    }
    #[test]
    fn lean_binary_history_vectors() {
        let input = b"abc\0xyz\xffabc\0xyz\xffabc\0xyz\xff\nabc xyz\n";
        let payload = [
            0x61, 0x61, 0x65, 0xa4, 0xf2, 0x11, 0xfb, 0x14, 0xf8, 0xf8, 0x32, 0x87, 0xcb, 0x83,
            0x66, 0x35, 0x50, 0xf6, 0x7f, 0x65, 0x92, 0x65, 0xbf, 0xdd, 0x82, 0xa1, 0x2c, 0x71,
            0x20,
        ];
        assert_eq!(decode::<false, true>(&payload, input.len()).unwrap(), input);
        assert_eq!(encode::<false, true>(input), payload);
        assert!(decode::<false, true>(&payload[..4], input.len()).is_err());
        let payload = [
            0x61, 0x61, 0x65, 0xa4, 0xf2, 0x11, 0xfb, 0x14, 0xf8, 0xf8, 0x32, 0x87, 0xcb, 0x83,
            0x66, 0x35, 0x50, 0xf6, 0x7f, 0x65, 0x9a, 0xf7, 0xe7, 0x94, 0xb8, 0xf4, 0x38, 0x37,
            0x60,
        ];
        assert_eq!(
            wrap::decode::<false, true>(&payload, input.len()).unwrap(),
            input
        );
        assert_eq!(wrap::encode::<false, true>(input), payload);
        assert!(wrap::decode::<false, true>(&payload[..4], input.len()).is_err());
    }
    #[test]
    fn published_prefix_payload() {
        let payload = [
            0x54, 0x41, 0x1a, 0x64, 0xac, 0x46, 0x14, 0x80, 0x73, 0xb9, 0x28, 0x21, 0x1f, 0xa6,
            0xf3, 0x6e, 0xb7, 0x63, 0xd0,
        ];
        let source = b"TAK mix. TAK mix.\0\xff";
        assert_eq!(
            decode::<false, false>(&payload, source.len()).unwrap(),
            source
        );
        assert!(decode::<false, false>(&payload[..8], source.len()).is_err());
    }
    #[test]
    fn copy_overlap_and_hash_replacement() {
        let mut data = b"ab".repeat(8192);
        data.extend((0..65536).map(|i| hash(i) as u8));
        assert_eq!(
            decode::<false, false>(&encode::<false, false>(&data), data.len()).unwrap(),
            data
        );
        let states = states(&odds_tables().0, false);
        let mut table = [Tree::default(); 4];
        for i in 1..=4 {
            let j = lookup::<false>(&mut table, i << 17, &states);
            table[j].set(0, 1);
        }
        let new = lookup::<false>(&mut table, 15 << 16, &states);
        assert_eq!(table[new].get(0), 0);
    }

    #[test]
    fn field_vectors() {
        let input = b"x=[abc]; x=[abc];\nx=[def]; x=[abc];\n";
        let payload = [
            120, 39, 107, 10, 156, 29, 248, 80, 185, 229, 122, 171, 40, 243, 253, 18, 157, 182, 72,
            49, 24, 1, 112, 176, 51, 181, 98, 101, 212,
        ];
        assert_eq!(decode::<true, false>(&payload, input.len()).unwrap(), input);
        assert_eq!(encode::<true, false>(input), payload);
        assert!(decode::<true, false>(&payload[..4], input.len()).is_err());
        let payload = [
            120, 39, 107, 10, 156, 29, 248, 80, 185, 229, 122, 171, 40, 243, 253, 18, 195, 54, 6,
            214, 90, 57, 92, 74, 128, 154, 41, 224,
        ];
        assert_eq!(
            wrap::decode::<true, false>(&payload, input.len()).unwrap(),
            input
        );
        assert_eq!(wrap::encode::<true, false>(input), payload);
        assert!(wrap::decode::<true, false>(&payload[..4], input.len()).is_err());
    }
    #[test]
    fn field_stack_and_binary_data() {
        let mut data = b"[<({".repeat(90);
        data.extend_from_slice(b"\n");
        data.extend(b")]}>".repeat(100));
        data.extend((0..8192).map(|i| hash(i) as u8));
        assert_eq!(
            decode::<true, false>(&encode::<true, false>(&data), data.len()).unwrap(),
            data
        );
        assert_eq!(
            wrap::decode::<true, false>(&wrap::encode::<true, false>(&data), data.len()).unwrap(),
            data
        );
    }
}

fn byte_class(b: u8) -> u32 {
    match b {
        b'a'..=b'z' => 1,
        b'A'..=b'Z' => 2,
        b'0'..=b'9' => 3,
        b' ' => 4,
        b'\n' => 5,
        0 => 6,
        128..=255 => 7,
        _ => 8,
    }
}
