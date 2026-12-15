//! RFC 0194. Structural keys and RFC 0176 probability calibration.

#[derive(Default)]
pub(super) struct Fields {
    marks: u32,
    age: u32,
    column: u32,
    number: u32,
    start: u32,
    stack: [u8; 32],
    depth: usize,
}

impl Fields {
    pub fn keys(&self, pair: u32, word: u32) -> [u32; 8] {
        let mark = self.marks & 255;
        let scope = u32::from(self.stack[self.depth]);
        let third = (self.marks >> 16) & 255;
        [
            mark << 16 | pair,
            self.marks << 16 | pair,
            word ^ mark.rotate_left(21),
            mark << 16 | self.age.min(255) << 8 | (pair & 255),
            scope << 24 | self.number.min(255) << 16 | pair,
            scope << 24 | self.column.min(255) << 16 | pair,
            scope << 24 | third << 16 | pair,
            (self.start << 16) ^ word ^ scope.rotate_left(11),
        ]
    }

    pub fn observe(&mut self, b: u8) {
        if self.column < 2 {
            self.start = (self.start << 8) | u32::from(b);
        }
        self.column += 1;
        if b == b'\n' {
            self.column = 0;
            self.number = 0;
            self.start = 0;
            self.depth = 0;
        } else if b.is_ascii_punctuation() {
            self.number += 1;
            if b"([{<".contains(&b) && self.depth < self.stack.len() - 1 {
                self.depth += 1;
                self.stack[self.depth] = b;
            } else if b")]}>".contains(&b) {
                self.depth = self.depth.saturating_sub(1);
            }
        } else {
            self.age += 1;
            return;
        }
        self.marks = (self.marks << 8) | u32::from(b);
        self.age = 0;
    }
}

pub(super) struct Calibration<const FULL: bool> {
    rows: Vec<[i32; 32]>,
    recent: usize,
    indices: [usize; 7],
    bin: usize,
}

impl<const FULL: bool> Calibration<FULL> {
    // RFC 0205 keeps only the three interaction rows.
    const START: usize = if FULL { 0 } else { 4 };

    pub fn new(inv: &[u16]) -> Self {
        let row = std::array::from_fn(|i| {
            let at = ((i as i32 - 16) * 256 + 3072).clamp(0, 6144);
            i32::from(inv[at as usize]) << 12
        });
        Self {
            rows: vec![row; if FULL { 58368 } else { 24576 }],
            recent: 0,
            indices: [0; 7],
            bin: 0,
        }
    }

    pub fn predict(&mut self, q: u16, odds: i32, ids: [usize; 4], pair: u32) -> u16 {
        // The mixer puts the byte row before the support row. RFC 0176
        // puts support first. The class row stays in the same range.
        let [prefix, byte_row, support, classes] = ids;
        let byte = byte_row - 256;
        let (mask, first, second, errors) = if FULL {
            (16383, 1024, 17408, 50176)
        } else {
            (8191, 0, 8192, 16384)
        };
        self.indices = [
            prefix,
            byte + 512,
            support - 256,
            classes,
            first + ((prefix * 241 + byte) & mask),
            second + ((pair as usize * 241 + prefix) & (errors - second - 1)),
            errors + self.recent * 256 + prefix,
        ];
        // For q in 1..=4095 the split lies between bins 4 and 28.
        self.bin = ((odds + 4096) >> 8) as usize;
        let frac = odds & 255;
        let mut sum = 0;
        for &i in &self.indices[Self::START..] {
            let row = &self.rows[i];
            sum += ((row[self.bin] >> 6) * (256 - frac) + (row[self.bin + 1] >> 6) * frac) >> 14;
        }
        ((i32::from(q) * 4 + sum * 12 / (7 - Self::START as i32) + 8) >> 4).clamp(1, 4095) as u16
    }

    pub fn update(&mut self, q: u16, bit: bool) {
        self.recent = ((self.recent << 1) | usize::from((q < 2048) != bit)) & 31;
        let target = if bit { 0 } else { (4096 << 12) + 64 };
        for &i in &self.indices[Self::START..] {
            for v in &mut self.rows[i][self.bin..=self.bin + 1] {
                *v += (target - *v) >> 6;
            }
        }
    }
}
