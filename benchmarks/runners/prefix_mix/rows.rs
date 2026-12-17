//! RFC 0217. Infer row width from a bounded decoded window.
pub(super) fn stride(history: &[u8]) -> usize {
    let n = history.len();
    let distance = |lag: usize| {
        (n - 3584..n)
            .step_by(8)
            .map(|i| {
                let word = |i: usize| u64::from_le_bytes(history[i..i + 8].try_into().unwrap());
                (word(i) ^ word(i - lag)).count_ones()
            })
            .sum::<u32>()
    };
    let (best, lag) = (8..=512).map(|lag| (distance(lag), lag)).min().unwrap();
    if best <= 3584 && 4 * best < 3 * distance(1) {
        lag
    } else {
        0
    }
}

pub(super) fn contexts(history: &[u8], lag: usize) -> [u32; 8] {
    let n = history.len();
    let back = |i| u32::from(history[n - i]);
    let f = back(1);
    let above = back(lag);
    let right = back(lag - 1);
    let two = back(2 * lag);
    let triple = back(lag + 1) << 16 | above << 8 | right;
    let (a, b) = if lag <= 56 {
        // Skip padding beyond the four contiguous byte contexts.
        let id = (5..=lag).map(back).find(|&v| v != 0).unwrap_or(0);
        (id << 8 | f, id << 8 | above)
    } else {
        (triple << 8 | f, above << 16 | back(2) << 8 | f)
    };
    [
        a,
        b,
        (above ^ two) << 8 | f,
        above << 16 | right << 8 | two,
        above,
        above << 8 | f,
        triple,
        above << 8 | two,
    ]
}

// RFC 0219. Reserve the entire operand even when its high byte fails
// the filter. Otherwise the next conversion can change that decision.
pub(super) fn convert_calls(data: &mut [u8], inverse: bool) {
    let mut i = 0;
    while i + 5 <= data.len() {
        if data[i] != 0xe8 {
            i += 1;
            continue;
        }
        if matches!(data[i + 4], 0 | 255) {
            let value = u32::from_le_bytes(data[i + 1..i + 5].try_into().unwrap());
            let next = (i + 5) as u32;
            let target = if inverse {
                value.wrapping_sub(next)
            } else {
                value.wrapping_add(next)
            };
            data[i + 1..i + 4].copy_from_slice(&target.to_le_bytes()[..3]);
        }
        i += 5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disjoint_calls_preserve_markers_and_tails() {
        // RFC 0218 let the inner E8 carry into FE, changing the first
        // marker's classification on decode. Both must stay untouched.
        let overlap = [0xe8, 0xe8, 0xfa, 0xff, 0xfe, 0];
        let mut bytes = overlap;
        convert_calls(&mut bytes, false);
        assert_eq!(bytes, overlap);
        let mut source = [
            0xe8, 0xff, 0xff, 0xff, 0xff, 0xe8, 1, 0, 0, 0, 0xe8, 1, 2, 3,
        ];
        let original = source;
        convert_calls(&mut source, false);
        assert_eq!(
            source,
            [0xe8, 4, 0, 0, 0xff, 0xe8, 11, 0, 0, 0, 0xe8, 1, 2, 3]
        );
        convert_calls(&mut source, true);
        assert_eq!(source, original);
    }

    #[test]
    fn calls_round_trip_all_high_bytes() {
        let mut source = Vec::new();
        for high in 0..=255 {
            source.extend_from_slice(&[0xe8, 0xe8, 0xff, 0xff, high, 0xe9, 0, 0, 0, 0]);
        }
        let mut bytes = source.clone();
        convert_calls(&mut bytes, false);
        for (high, pair) in bytes.chunks_exact(10).enumerate() {
            assert_eq!(pair[4], high as u8);
            assert_eq!(pair[5..], [0xe9, 0, 0, 0, 0]);
            assert_eq!(pair[1..4] == [0xe8, 0xff, 0xff], !matches!(high, 0 | 255));
        }
        convert_calls(&mut bytes, true);
        assert_eq!(bytes, source);
        let payload = super::super::encode_rows::<true>(&source);
        assert_eq!(
            super::super::decode_rows::<true>(&payload, source.len()).unwrap(),
            source
        );
    }

    #[test]
    fn detect_rows_and_skip_padding() {
        let mut history = [0; 4096];
        assert_eq!(stride(&history), 0);
        history[4096 - 56] = 9;
        history[4096 - 7] = 8;
        history[4096 - 4] = 7;
        history[4096 - 1] = 6;
        assert_eq!(contexts(&history, 56)[..2], [0x806, 0x809]);
        assert_eq!(contexts(&history, 57)[..2], [0x906, 6]);
        history[4096 - 7] = 0;
        assert_eq!(contexts(&history, 8)[0], 6);
        assert_eq!(contexts(&history, 56)[0], 0x906);
    }

    #[test]
    fn row_transition_vector() {
        let mut input: Vec<u8> = (0..4500).map(|i| (i % 13 * 17) as u8).collect();
        input[4201] = 255;
        assert_eq!(stride(&input[..4096]), 13);
        let payload = [
            0x00, 0x13, 0x18, 0xda, 0x10, 0x15, 0x0a, 0x7e, 0xa6, 0xf9, 0xa6, 0x3c, 0x0d, 0xf5,
            0xb7, 0xc5, 0x0d, 0x23, 0x3a, 0x2d, 0x23, 0x4f, 0x07, 0x90, 0xae, 0x65, 0x49, 0xe2,
            0x39, 0x58, 0x38, 0x07, 0x62, 0x9c, 0x07, 0xc5, 0x54, 0x2c, 0xaf, 0x03, 0x1c, 0x83,
            0x6a, 0x0e, 0x32, 0xc6, 0x4d, 0x7e, 0xca, 0xab, 0x81, 0xe9, 0x41, 0x84, 0x55, 0x80,
        ];
        assert_eq!(super::super::encode_rows::<false>(&input), payload);
        assert_eq!(
            super::super::decode_rows::<false>(&payload, input.len()).unwrap(),
            input
        );
        assert!(super::super::decode_rows::<false>(&payload[..32], input.len()).is_err());
    }
}
