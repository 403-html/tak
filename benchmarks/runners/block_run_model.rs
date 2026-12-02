use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};

const SCALE: u32 = 4096;
const MAX_BLOCK: usize = 64 << 20;
const HALF: u64 = 1 << 31;
const QUARTER: u64 = HALF / 2;

trait Bits {
    fn bit(&mut self, probability: &mut u16, expected: bool) -> bool;
}

fn adapt(probability: &mut u16, bit: bool) {
    let value = u32::from(*probability);
    let next = if bit {
        value - (value >> 5).max(1)
    } else {
        value + ((SCALE - value) >> 5).max(1)
    };
    *probability = next.clamp(1, SCALE - 1) as u16;
}

struct Encoder {
    low: u64,
    high: u64,
    pending: usize,
    bytes: Vec<u8>,
    byte: u8,
    used: u8,
}

impl Encoder {
    fn new() -> Self {
        Self {
            low: 0,
            high: u32::MAX as u64,
            pending: 0,
            bytes: Vec::new(),
            byte: 0,
            used: 0,
        }
    }

    fn emit(&mut self, bit: bool) {
        self.byte = (self.byte << 1) | u8::from(bit);
        self.used += 1;
        if self.used == 8 {
            self.bytes.push(self.byte);
            self.used = 0;
            self.byte = 0;
        }
    }

    fn emit_pending(&mut self, bit: bool) {
        self.emit(bit);
        for _ in 0..self.pending {
            self.emit(!bit);
        }
        self.pending = 0;
    }

    fn finish(mut self) -> Vec<u8> {
        self.pending += 1;
        self.emit_pending(self.low >= QUARTER);
        if self.used != 0 {
            self.bytes.push(self.byte << (8 - self.used));
        }
        self.bytes
    }
}

impl Bits for Encoder {
    fn bit(&mut self, probability: &mut u16, bit: bool) -> bool {
        let middle = self.low + (((self.high - self.low + 1) * u64::from(*probability)) >> 12);
        if bit {
            self.low = middle;
        } else {
            self.high = middle - 1;
        }
        loop {
            let shift = if self.high < HALF {
                self.emit_pending(false);
                0
            } else if self.low >= HALF {
                self.emit_pending(true);
                HALF
            } else if self.low >= QUARTER && self.high < HALF + QUARTER {
                self.pending += 1;
                QUARTER
            } else {
                break;
            };
            self.low = (self.low - shift) << 1;
            self.high = ((self.high - shift) << 1) | 1;
        }
        adapt(probability, bit);
        bit
    }
}

struct Decoder<'a> {
    low: u64,
    high: u64,
    value: u64,
    source: &'a [u8],
    at: usize,
}

impl<'a> Decoder<'a> {
    fn new(source: &'a [u8]) -> Self {
        let mut reader = Self {
            low: 0,
            high: u32::MAX as u64,
            value: 0,
            source,
            at: 0,
        };
        for _ in 0..32 {
            reader.value = (reader.value << 1) | reader.read();
        }
        reader
    }

    fn read(&mut self) -> u64 {
        let result = self
            .source
            .get(self.at / 8)
            .map_or(0, |byte| (byte >> (7 - self.at % 8)) & 1);
        self.at += 1;
        u64::from(result)
    }
}

impl Bits for Decoder<'_> {
    fn bit(&mut self, probability: &mut u16, _: bool) -> bool {
        let middle = self.low + (((self.high - self.low + 1) * u64::from(*probability)) >> 12);
        let bit = self.value >= middle;
        if bit {
            self.low = middle;
        } else {
            self.high = middle - 1;
        }
        loop {
            let shift = if self.high < HALF {
                0
            } else if self.low >= HALF {
                HALF
            } else if self.low >= QUARTER && self.high < HALF + QUARTER {
                QUARTER
            } else {
                break;
            };
            self.low = (self.low - shift) << 1;
            self.high = ((self.high - shift) << 1) | 1;
            self.value = ((self.value - shift) << 1) | self.read();
        }
        adapt(probability, bit);
        bit
    }
}

const INITIAL: u16 = (SCALE / 2) as u16;

struct Runs {
    rank_magnitude: Vec<u16>,
    rank_bits: Vec<u16>,
    length_magnitude: Vec<u16>,
    length_bits: Vec<u16>,
    order: [u8; 256],
    rank_log: usize,
    length_log: usize,
}

impl Runs {
    fn new() -> Self {
        Self {
            rank_magnitude: vec![INITIAL; 9 * 8 * 9],
            rank_bits: vec![INITIAL; 9 * 8 * 512],
            length_magnitude: vec![INITIAL; 256 * 9 * 4 * 27],
            length_bits: vec![INITIAL; 256 * 9 * 27 * 27],
            order: std::array::from_fn(|i| i as u8),
            rank_log: 0,
            length_log: 0,
        }
    }

    fn rank(&mut self, coder: &mut impl Bits, value: usize) -> usize {
        let log = value.ilog2() as usize;
        let context = self.rank_log * 8 + self.length_log.min(7);
        let mut level = 0;
        while level < 8 && coder.bit(&mut self.rank_magnitude[context * 9 + level], level < log) {
            level += 1;
        }
        let mut prefix = 1;
        for shift in (0..level).rev() {
            let bit = coder.bit(
                &mut self.rank_bits[context * 512 + prefix],
                value & (1 << shift) != 0,
            );
            prefix = prefix * 2 + usize::from(bit);
        }
        self.rank_log = level;
        prefix
    }

    fn symbol(&mut self, rank: usize) -> u8 {
        let byte = self.order[rank];
        self.order.copy_within(..rank, 1);
        self.order[0] = byte;
        byte
    }

    fn length(&mut self, coder: &mut impl Bits, value: usize, byte: u8) -> usize {
        let log = value.ilog2() as usize;
        let context = usize::from(byte) * 9 + self.rank_log;
        let mag = (context * 4 + self.length_log.min(3)) * 27;
        let mut level = 0;
        while level < 26 && coder.bit(&mut self.length_magnitude[mag + level], level < log) {
            level += 1;
        }
        let mut result = 1;
        for shift in (0..level).rev() {
            let bit = coder.bit(
                &mut self.length_bits[(context * 27 + level) * 27 + shift],
                value & (1 << shift) != 0,
            );
            result = result * 2 + usize::from(bit);
        }
        self.length_log = level;
        result
    }
}

fn encode(input: &[u8]) -> Vec<u8> {
    let mut coder = Encoder::new();
    let mut model = Runs::new();
    let mut at = 0;
    while let Some(&symbol) = input.get(at) {
        let length = input[at..]
            .iter()
            .take_while(|&&byte| byte == symbol)
            .count();
        let rank = model
            .order
            .iter()
            .position(|&byte| byte == symbol)
            .expect("permutation");
        model.rank(&mut coder, rank + usize::from(at == 0));
        model.symbol(rank);
        model.length(&mut coder, length, symbol);
        at += length;
    }
    coder.finish()
}

fn decode(input: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    let mut coder = Decoder::new(input);
    let mut model = Runs::new();
    let mut output = Vec::with_capacity(size);
    while output.len() != size {
        let rank = model.rank(&mut coder, 1) - usize::from(output.is_empty());
        if rank >= 256 {
            return Err("invalid run rank");
        }
        let symbol = model.symbol(rank);
        let length = model.length(&mut coder, 1, symbol);
        if length > size - output.len() {
            return Err("invalid run length");
        }
        output.resize(output.len() + length, symbol);
    }
    if coder.at > input.len() * 8 + 30 {
        return Err("truncated range stream");
    }
    Ok(output)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() < 3 || fs::metadata(&args[1])?.len() > 2 * MAX_BLOCK as u64 {
        return Err("invalid run input extent".into());
    }
    let input = fs::read(&args[1])?;
    let result = match args.as_slice() {
        [mode, _, _] if mode == "encode" && input.len() <= MAX_BLOCK => encode(&input),
        [mode, _, _, size] if mode == "decode" => {
            let size: usize = size.parse()?;
            if size > MAX_BLOCK {
                return Err("invalid run output extent".into());
            }
            decode(&input, size)?
        }
        _ => return Err("expected encode INPUT OUTPUT or decode INPUT OUTPUT SIZE".into()),
    };
    BufWriter::new(
        File::options()
            .write(true)
            .create_new(true)
            .open(&args[2])?,
    )
    .write_all(&result)?;
    Ok(())
}
