use std::collections::VecDeque;
use std::io::{self, Read, Seek, SeekFrom, Write};

use super::variable_order::IntegerVariableOrder;
use tak_context::{ByteModel, Match8Model};

use super::{
    AdaptiveDistribution, Block, BlockByteModel, Entry, HASH_MULTIPLIER, HEADER_LEN, LzEncodeStats,
    LzError, LzStreamError, MAGIC, MAX_DISTANCE, MAX_MATCH, MIN_MATCH, StandardMatchModel,
    StreamRangeEncoder, TABLE_LEN, encode_adaptive_streaming, encode_bucket_streaming, key_at,
    stream_crc, table_index,
};

const SEGMENT_LEN: usize = 65_536;
const NICE_LENGTH: usize = 1_024;
const SHORT_LENGTHS: usize = 64;
const SYMBOLS: usize = 32;

#[derive(Clone, Copy)]
pub(super) enum ParseProfile {
    Legacy,
    Repriced,
    BucketEdges,
    LiteralRunPrices,
    ExactLiteralRuns,
    LongPrefix,
    ShiftedAnchor,
    CombinedMatchSearch,
    MatchChain,
    DeepMatchChain,
    WideMatchChain,
    ChainShorterMatch,
    ChainDistancePrice,
}

#[derive(Clone, Copy, Default)]
struct Candidate {
    length: u32,
    distance: u32,
}

struct Prices {
    types: [f64; 3],
    literal_lengths: [f64; SYMBOLS],
    match_lengths: [f64; SYMBOLS],
    distances: [f64; SYMBOLS],
}

impl Prices {
    fn new(state: &CoderState) -> Self {
        Self {
            types: symbol_prices(&state.types),
            literal_lengths: symbol_prices(&state.literal_lengths),
            match_lengths: symbol_prices(&state.match_lengths),
            distances: symbol_prices(&state.distances),
        }
    }

    fn literal_start(&self) -> f64 {
        self.types[0] + self.literal_lengths[0]
    }

    fn literal_extension(&self, length: usize) -> f64 {
        bucket_price(&self.literal_lengths, length)
            - bucket_price(&self.literal_lengths, length - 1)
    }

    fn match_cost(
        &self,
        length: usize,
        distance: usize,
        from_literal: bool,
        structural_types: bool,
    ) -> f64 {
        let type_cost = if structural_types && from_literal {
            0.0
        } else {
            self.types[1]
        };
        type_cost
            + bucket_price(&self.match_lengths, length - MIN_MATCH)
            + bucket_price(&self.distances, distance - 1)
    }
}

fn symbol_prices<const N: usize>(distribution: &AdaptiveDistribution) -> [f64; N] {
    let total = f64::from(distribution.total).log2();
    let mut prices = [0.0; N];
    for (price, &count) in prices.iter_mut().zip(&distribution.counts) {
        *price = total - f64::from(count).log2();
    }
    prices
}

fn bucket_of(value: usize) -> usize {
    let shifted = value + 1;
    usize::try_from(usize::BITS - 1 - shifted.leading_zeros()).expect("bucket fits usize")
}

fn bucket_price(prices: &[f64; SYMBOLS], value: usize) -> f64 {
    let bucket = bucket_of(value);
    prices[bucket] + f64::from(u32::try_from(bucket).expect("bucket is below 64"))
}

struct CoderState {
    structural_types: bool,
    types: AdaptiveDistribution,
    literal_lengths: AdaptiveDistribution,
    match_lengths: AdaptiveDistribution,
    distances: AdaptiveDistribution,
}

struct Emitter {
    state: CoderState,
    blocks: Vec<Block>,
    literal_start: usize,
    literal_length: usize,
}

impl Emitter {
    fn new(structural_types: bool) -> Self {
        Self {
            state: CoderState {
                structural_types,
                types: AdaptiveDistribution::new(if structural_types { 2 } else { 3 }),
                literal_lengths: AdaptiveDistribution::new(SYMBOLS),
                match_lengths: AdaptiveDistribution::new(SYMBOLS),
                distances: AdaptiveDistribution::new(SYMBOLS),
            },
            blocks: Vec::new(),
            literal_start: 0,
            literal_length: 0,
        }
    }

    fn literal(&mut self, position: usize) {
        if self.literal_length == 0 {
            self.literal_start = position;
        }
        debug_assert_eq!(self.literal_start + self.literal_length, position);
        self.literal_length += 1;
    }

    fn flush_literal(&mut self) {
        if self.literal_length == 0 {
            return;
        }
        self.state.types.update(0);
        self.state
            .literal_lengths
            .update(bucket_of(self.literal_length - 1));
        self.blocks.push(Block::Literal {
            start: self.literal_start,
            length: self.literal_length,
        });
        self.literal_length = 0;
    }

    fn matched(&mut self, length: usize, distance: usize) {
        let follows_literal = self.literal_length != 0;
        self.flush_literal();
        if !self.state.structural_types || !follows_literal {
            self.state.types.update(1);
        }
        self.state
            .match_lengths
            .update(bucket_of(length - MIN_MATCH));
        self.state.distances.update(bucket_of(distance - 1));
        self.blocks.push(Block::Match { length, distance });
    }
}

pub(super) trait PricedInput {
    fn len(&self) -> usize;

    fn byte(&mut self, position: usize) -> Result<u8, LzStreamError>;

    fn key(&mut self, position: usize) -> Result<Option<u64>, LzStreamError>;

    fn match_length(
        &mut self,
        position: usize,
        candidate: usize,
        limit: usize,
    ) -> Result<usize, LzStreamError>;
}

struct SliceInput<'a>(&'a [u8]);

impl PricedInput for SliceInput<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn byte(&mut self, position: usize) -> Result<u8, LzStreamError> {
        Ok(self.0[position])
    }

    fn key(&mut self, position: usize) -> Result<Option<u64>, LzStreamError> {
        Ok(key_at(self.0, position))
    }

    fn match_length(
        &mut self,
        position: usize,
        candidate: usize,
        limit: usize,
    ) -> Result<usize, LzStreamError> {
        let mut length = MIN_MATCH;
        while length < limit && self.0[candidate + length] == self.0[position + length] {
            length += 1;
        }
        Ok(length)
    }
}

pub(super) fn parse_priced(input: &[u8]) -> Vec<Block> {
    parse_priced_mode(input, false)
}

pub(super) fn parse_priced_structural(input: &[u8]) -> Vec<Block> {
    parse_priced_mode(input, true)
}

pub(super) fn parse_priced_associative(input: &[u8]) -> Vec<Block> {
    parse_priced_mode_with_table(input, false, true)
}

pub(super) fn parse_priced_backoff(input: &[u8]) -> Vec<Block> {
    collect_priced_blocks(input, false, false, ParseProfile::Repriced)
}

fn parse_priced_mode(input: &[u8], structural_types: bool) -> Vec<Block> {
    parse_priced_mode_with_table(input, structural_types, false)
}

fn parse_priced_mode_with_table(
    input: &[u8],
    structural_types: bool,
    associative: bool,
) -> Vec<Block> {
    collect_priced_blocks(input, structural_types, associative, ParseProfile::Legacy)
}

fn collect_priced_blocks(
    input: &[u8],
    structural_types: bool,
    associative: bool,
    profile: ParseProfile,
) -> Vec<Block> {
    let mut blocks = Vec::new();
    parse_priced_with_table(
        &mut SliceInput(input),
        |_, block| {
            blocks.push(block);
            Ok(())
        },
        structural_types,
        associative,
        profile,
    )
    .expect("in-memory input cannot fail");
    blocks
}

fn parse_priced_with_table<I: PricedInput>(
    input: &mut I,
    mut sink: impl FnMut(&mut I, Block) -> Result<(), LzStreamError>,
    structural_types: bool,
    associative: bool,
    profile: ParseProfile,
) -> Result<(), LzStreamError> {
    let input_len = input.len();
    let mut table = ParserTable::new(associative);
    let mut long_prefix = matches!(
        profile,
        ParseProfile::LongPrefix | ParseProfile::CombinedMatchSearch
    )
    .then(LongPrefixTable::new);
    let mut chain = matches!(
        profile,
        ParseProfile::MatchChain
            | ParseProfile::DeepMatchChain
            | ParseProfile::WideMatchChain
            | ParseProfile::ChainShorterMatch
            | ParseProfile::ChainDistancePrice
    )
    .then(|| match profile {
        ParseProfile::WideMatchChain => MatchChain::new(64, WIDE_CHAIN_WINDOW),
        ParseProfile::DeepMatchChain => MatchChain::new(64, CHAIN_WINDOW),
        _ => MatchChain::new(CHAIN_LIMIT, CHAIN_WINDOW),
    });
    let mut model = if matches!(profile, ParseProfile::Legacy) {
        LiteralPrices::Match8(Match8Model::new())
    } else {
        LiteralPrices::VariableOrder(IntegerVariableOrder::new())
    };
    let shifted_anchor = matches!(
        profile,
        ParseProfile::ShiftedAnchor | ParseProfile::CombinedMatchSearch
    );
    let mut emitter = Emitter::new(structural_types);
    let mut candidates: Vec<[Candidate; 4]> = Vec::with_capacity(SEGMENT_LEN);
    let mut literal_bits: Vec<f64> = Vec::with_capacity(SEGMENT_LEN);
    let mut position = 0;
    while position < input_len {
        let start = position;
        candidates.clear();
        literal_bits.clear();
        let mut forced = None;
        let distance_prices = matches!(profile, ParseProfile::ChainDistancePrice)
            .then(|| symbol_prices(&emitter.state.distances));
        while position < input_len && position - start < SEGMENT_LEN {
            let key = input.key(position)?;
            let [longest, nearest] = find_candidates(input, position, key, &table)?;
            let (extra, alternative) = match (&mut long_prefix, &chain) {
                (_, Some(chain)) => chain.search_extras(
                    input,
                    position,
                    key.and_then(|key| table.entry(key)),
                    [longest, nearest],
                    profile,
                    distance_prices.as_ref(),
                )?,
                (prefix, None) => find_indexed_extras(
                    input,
                    position,
                    key,
                    &table,
                    prefix.as_mut(),
                    shifted_anchor,
                    longest,
                )?,
            };
            let found = [longest, nearest, extra, alternative];
            if let Some(candidate) = forced_match(longest, [extra, alternative]) {
                forced = Some(candidate);
                break;
            }
            candidates.push(found);
            let byte = input.byte(position)?;
            literal_bits.push(model.bits(byte));
            insert_position(&mut table, chain.as_mut(), key, position);
            model.update(byte);
            position += 1;
        }
        solve_segment(start, &candidates, &literal_bits, &mut emitter, profile);
        if let Some(candidate) = forced {
            let length = candidate.length as usize;
            emitter.matched(length, candidate.distance as usize);
            for consumed in position..position + length {
                let key = input.key(consumed)?;
                insert_position(&mut table, chain.as_mut(), key, consumed);
                if let Some(prefix) = &mut long_prefix {
                    if consumed != position {
                        prefix.record(input, consumed, key)?;
                    }
                }
                model.update(input.byte(consumed)?);
            }
            position += length;
        }
        for block in emitter.blocks.drain(..) {
            sink(input, block)?;
        }
    }
    emitter.flush_literal();
    for block in emitter.blocks.drain(..) {
        sink(input, block)?;
    }
    Ok(())
}

fn forced_match(mut longest: Candidate, extras: [Candidate; 2]) -> Option<Candidate> {
    for candidate in extras {
        if candidate.length > longest.length {
            longest = candidate;
        }
    }
    (longest.length as usize >= NICE_LENGTH).then_some(longest)
}

const CHAIN_WINDOW: usize = 1 << 20;
const WIDE_CHAIN_WINDOW: usize = 8 << 20;
const CHAIN_LIMIT: usize = 16;
const NO_LINK: u32 = u32::MAX;

struct MatchChain {
    links: Vec<u32>,
    probe_limit: usize,
}

impl MatchChain {
    fn new(probe_limit: usize, window: usize) -> Self {
        debug_assert!(window.is_power_of_two() && window <= MAX_DISTANCE);
        Self {
            links: vec![NO_LINK; window],
            probe_limit,
        }
    }

    fn search_extras(
        &self,
        input: &mut impl PricedInput,
        position: usize,
        entry: Option<Entry>,
        ordinary: [Candidate; 2],
        profile: ParseProfile,
        distance_prices: Option<&[f64; SYMBOLS]>,
    ) -> Result<(Candidate, Candidate), LzStreamError> {
        let mut visited = [Candidate::default(); CHAIN_LIMIT - 2];
        let [best, previous] =
            self.search(input, position, entry, ordinary[0], |probe, candidate| {
                if distance_prices.is_some() {
                    visited[probe - 2] = candidate;
                }
            })?;
        let alternative = match (profile, distance_prices) {
            (ParseProfile::ChainShorterMatch, _) => previous,
            (_, Some(prices)) => {
                select_cheaper_match(&visited, [ordinary[0], ordinary[1], best], prices)
            }
            _ => Candidate::default(),
        };
        Ok((best, alternative))
    }

    fn search(
        &self,
        input: &mut impl PricedInput,
        position: usize,
        entry: Option<Entry>,
        ordinary: Candidate,
        mut visit: impl FnMut(usize, Candidate),
    ) -> Result<[Candidate; 2], LzStreamError> {
        let mut best = Candidate::default();
        let mut previous = Candidate::default();
        if ordinary.length as usize >= NICE_LENGTH {
            return Ok([best, previous]);
        }
        let Some(entry) = entry else {
            return Ok([best, previous]);
        };
        let mut source = entry.position;
        for probe in 0..self.probe_limit {
            let index = usize::try_from(source).expect("encoder position fits usize");
            if source == NO_LINK || index >= position || position - index > self.links.len() {
                break;
            }
            if probe >= 2 {
                if let Some(candidate) = candidate_at(input, position, source)? {
                    visit(probe, candidate);
                    if candidate.length > ordinary.length.max(best.length) {
                        previous = best;
                        best = candidate;
                        if best.length as usize >= NICE_LENGTH {
                            break;
                        }
                    }
                }
            }
            source = self.links[index & (self.links.len() - 1)];
        }
        Ok([best, previous])
    }
}

fn select_cheaper_match(
    visited: &[Candidate],
    references: [Candidate; 3],
    prices: &[f64; SYMBOLS],
) -> Candidate {
    let mut best = Candidate::default();
    let mut best_saving = 0.0;
    for &candidate in visited {
        if candidate.length == 0 {
            continue;
        }
        let shared_length = (candidate.length as usize).min(MIN_MATCH + SHORT_LENGTHS - 1);
        let reference_price = references
            .iter()
            .filter(|reference| reference.length as usize >= shared_length)
            .map(|reference| bucket_price(prices, reference.distance as usize - 1))
            .fold(f64::INFINITY, f64::min);
        let saving = reference_price - bucket_price(prices, candidate.distance as usize - 1);
        if saving > 0.0
            && (saving > best_saving
                || (saving.total_cmp(&best_saving).is_eq() && candidate.length > best.length))
        {
            best = candidate;
            best_saving = saving;
        }
    }
    best
}

fn insert_position(
    table: &mut ParserTable,
    chain: Option<&mut MatchChain>,
    key: Option<u64>,
    position: usize,
) {
    if let (Some(chain), Some(key)) = (chain, key) {
        let prior = table.entry(key).map_or(NO_LINK, |entry| entry.position);
        let slot = position & (chain.links.len() - 1);
        chain.links[slot] = prior;
    }
    table.insert(key, position);
}

const LONG_PREFIX_BITS: u32 = 18;

#[derive(Clone, Copy, Default)]
struct LongPrefixEntry {
    key: [u64; 2],
    position: Option<std::num::NonZeroU32>,
}

struct LongPrefixTable(Vec<LongPrefixEntry>);

impl LongPrefixTable {
    fn new() -> Self {
        Self(vec![LongPrefixEntry::default(); 1 << LONG_PREFIX_BITS])
    }

    fn find_longer(
        &mut self,
        input: &mut impl PricedInput,
        position: usize,
        key: Option<u64>,
        longest: Candidate,
    ) -> Result<Candidate, LzStreamError> {
        let Some(prior) = self.record(input, position, key)? else {
            return Ok(Candidate::default());
        };
        Ok(candidate_at(input, position, prior)?
            .filter(|found| found.length > longest.length)
            .unwrap_or_default())
    }

    fn record(
        &mut self,
        input: &mut impl PricedInput,
        position: usize,
        first: Option<u64>,
    ) -> Result<Option<u32>, LzStreamError> {
        let Some(first) = first else {
            return Ok(None);
        };
        let Some(second) = input.key(position + MIN_MATCH)? else {
            return Ok(None);
        };
        let key = [first, second];
        let hash = (first ^ second.rotate_left(23)).wrapping_mul(HASH_MULTIPLIER);
        let index =
            usize::try_from(hash >> (64 - LONG_PREFIX_BITS)).expect("18-bit index fits usize");
        let entry = &mut self.0[index];
        let prior = if entry.key == key {
            entry.position.map(|position| position.get() - 1)
        } else {
            None
        };
        let encoded_position =
            u32::try_from(position + 1).expect("encoder input is bounded to u32");
        *entry = LongPrefixEntry {
            key,
            position: std::num::NonZeroU32::new(encoded_position),
        };
        Ok(prior)
    }
}

enum ParserTable {
    Direct(Vec<Entry>),
    Associative(Vec<[Entry; 2]>),
}

impl ParserTable {
    fn new(associative: bool) -> Self {
        if associative {
            Self::Associative(vec![[Entry::default(); 2]; TABLE_LEN / 2])
        } else {
            Self::Direct(vec![Entry::default(); TABLE_LEN])
        }
    }

    fn entry(&self, key: u64) -> Option<Entry> {
        match self {
            Self::Direct(table) => {
                let entry = table[table_index(key)];
                (entry.occupied && entry.key == key).then_some(entry)
            }
            Self::Associative(table) => table[table_index(key) >> 1]
                .iter()
                .copied()
                .find(|entry| entry.occupied && entry.key == key),
        }
    }

    fn insert(&mut self, key: Option<u64>, position: usize) {
        let Some(key) = key else {
            return;
        };
        let position = u32::try_from(position).expect("encoder input is bounded to u32");
        match self {
            Self::Direct(table) => update_entry(&mut table[table_index(key)], key, position),
            Self::Associative(table) => {
                let ways = &mut table[table_index(key) >> 1];
                let way = ways
                    .iter()
                    .position(|entry| entry.occupied && entry.key == key)
                    .or_else(|| ways.iter().position(|entry| !entry.occupied))
                    .unwrap_or_else(|| usize::from(ways[1].position < ways[0].position));
                update_entry(&mut ways[way], key, position);
            }
        }
    }
}

fn update_entry(entry: &mut Entry, key: u64, position: u32) {
    if entry.occupied && entry.key == key {
        entry.previous_position = entry.position;
        entry.has_previous = true;
        entry.position = position;
    } else {
        *entry = Entry {
            key,
            position,
            previous_position: 0,
            has_previous: false,
            occupied: true,
        };
    }
}

pub(super) const RING_LEN: usize = 128 * 1024 * 1024;
const READ_CHUNKS_PER_RING: usize = 128;
const OLD_PAGE_LEN: usize = 64 * 1024;

struct WindowInput<R> {
    input: R,
    len: usize,
    ring: Vec<u8>,
    ring_mask: usize,
    read_chunk: usize,
    loaded: usize,
    old_page: Vec<u8>,
    old_page_start: Option<usize>,
}

impl<R: Read + Seek> WindowInput<R> {
    fn new(input: R, len: usize, ring_len: usize) -> Self {
        debug_assert!(ring_len.is_power_of_two() && ring_len >= READ_CHUNKS_PER_RING);
        Self {
            input,
            len,
            ring: vec![0; ring_len],
            ring_mask: ring_len - 1,
            read_chunk: ring_len / READ_CHUNKS_PER_RING,
            loaded: 0,
            old_page: vec![0; OLD_PAGE_LEN],
            old_page_start: None,
        }
    }

    fn ensure(&mut self, end: usize) -> Result<(), LzStreamError> {
        let end = end.min(self.len);
        while self.loaded < end {
            let length = self.read_chunk.min(self.len - self.loaded);
            let offset = self.loaded & self.ring_mask;
            self.input.seek(SeekFrom::Start(self.loaded as u64))?;
            self.input
                .read_exact(&mut self.ring[offset..offset + length])?;
            self.loaded += length;
        }
        Ok(())
    }

    fn in_ring(&self, position: usize) -> bool {
        position < self.loaded && self.loaded - position <= self.ring.len()
    }

    fn old_byte(&mut self, position: usize) -> Result<u8, LzStreamError> {
        let start = position - position % OLD_PAGE_LEN;
        if self.old_page_start != Some(start) {
            let length = OLD_PAGE_LEN.min(self.len - start);
            self.input.seek(SeekFrom::Start(start as u64))?;
            self.input.read_exact(&mut self.old_page[..length])?;
            self.old_page_start = Some(start);
        }
        Ok(self.old_page[position - start])
    }
}

impl<R: Read + Seek> PricedInput for WindowInput<R> {
    fn len(&self) -> usize {
        self.len
    }

    fn byte(&mut self, position: usize) -> Result<u8, LzStreamError> {
        self.ensure(position + 1)?;
        if self.in_ring(position) {
            Ok(self.ring[position & self.ring_mask])
        } else {
            self.old_byte(position)
        }
    }

    fn key(&mut self, position: usize) -> Result<Option<u64>, LzStreamError> {
        let Some(end) = position
            .checked_add(MIN_MATCH)
            .filter(|&end| end <= self.len)
        else {
            return Ok(None);
        };
        self.ensure(end)?;
        let offset = position & self.ring_mask;
        if self.in_ring(position) {
            if let Some(bytes) = self.ring.get(offset..offset + MIN_MATCH) {
                return Ok(Some(u64::from_be_bytes(
                    bytes.try_into().expect("key has eight bytes"),
                )));
            }
        }
        let mut key = 0;
        for offset in 0..MIN_MATCH {
            key = (key << 8) | u64::from(self.byte(position + offset)?);
        }
        Ok(Some(key))
    }

    fn match_length(
        &mut self,
        position: usize,
        candidate: usize,
        limit: usize,
    ) -> Result<usize, LzStreamError> {
        self.ensure(position + limit)?;
        debug_assert!(self.in_ring(candidate));
        let mut length = MIN_MATCH;
        while length < limit
            && self.ring[(candidate + length) & self.ring_mask]
                == self.ring[(position + length) & self.ring_mask]
        {
            length += 1;
        }
        Ok(length)
    }
}

pub(super) fn encode_priced_stream(
    input: &mut (impl Read + Seek),
    output: &mut (impl Write + Seek),
) -> Result<LzEncodeStats, LzStreamError> {
    encode_priced_stream_with_model(
        input,
        output,
        RING_LEN,
        *MAGIC,
        StandardMatchModel::new(),
        false,
        ParseProfile::Legacy,
    )
}

pub(super) fn encode_priced_stream_with_model(
    input: &mut (impl Read + Seek),
    output: &mut (impl Write + Seek),
    ring_len: usize,
    magic: [u8; 4],
    mut model: impl BlockByteModel,
    structural_types: bool,
    profile: ParseProfile,
) -> Result<LzEncodeStats, LzStreamError> {
    let input_len = input.seek(SeekFrom::End(0))?;
    if input_len > u64::from(u32::MAX) {
        return Err(LzStreamError::InputTooLarge);
    }
    let crc = stream_crc(input, input_len)?;
    if output.seek(SeekFrom::End(0))? != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "TKLZ streaming output must be empty",
        )
        .into());
    }
    output.seek(SeekFrom::Start(0))?;
    output.write_all(&[0_u8; HEADER_LEN])?;

    let len = usize::try_from(input_len).map_err(|_| LzStreamError::InputTooLarge)?;
    let mut source = WindowInput::new(input, len, ring_len);
    let mut encoder = StreamRangeEncoder::new(&mut *output);
    let mut types = AdaptiveDistribution::new(if structural_types { 2 } else { 3 });
    let mut literal_lengths = AdaptiveDistribution::new(SYMBOLS);
    let mut match_lengths = AdaptiveDistribution::new(SYMBOLS);
    let mut distances = AdaptiveDistribution::new(SYMBOLS);
    let mut position = 0_usize;
    let mut previous_was_literal = false;
    parse_priced_with_table(
        &mut source,
        |source, block| {
            match block {
                Block::Literal { start, length } => {
                    debug_assert!(!previous_was_literal);
                    debug_assert_eq!(start, position);
                    encode_adaptive_streaming(&mut encoder, &mut types, 0)?;
                    encode_bucket_streaming(&mut encoder, &mut literal_lengths, length - 1)?;
                    for offset in 0..length {
                        model.set_phase(Some(super::literal_phase(offset)));
                        let byte = source.byte(start + offset)?;
                        let (low, high, total) = model.range(byte);
                        encoder.encode(low, high, total)?;
                        model.update(byte);
                    }
                    position += length;
                    previous_was_literal = true;
                }
                Block::Match { length, distance } => {
                    model.set_phase(None);
                    if !structural_types || !previous_was_literal {
                        encode_adaptive_streaming(&mut encoder, &mut types, 1)?;
                    }
                    encode_bucket_streaming(&mut encoder, &mut match_lengths, length - MIN_MATCH)?;
                    encode_bucket_streaming(&mut encoder, &mut distances, distance - 1)?;
                    for offset in 0..length {
                        model.update(source.byte(position + offset)?);
                    }
                    position += length;
                    previous_was_literal = false;
                }
            }
            Ok(())
        },
        false,
        false,
        profile,
    )?;
    if position != len {
        return Err(LzError::InvalidArtifact.into());
    }
    if !structural_types {
        encode_adaptive_streaming(&mut encoder, &mut types, 2)?;
    }
    let (output, payload_len) = encoder.finish()?;
    let artifact_len = (HEADER_LEN as u64)
        .checked_add(payload_len)
        .ok_or(LzError::InvalidArtifact)?;
    output.seek(SeekFrom::Start(0))?;
    output.write_all(&magic)?;
    output.write_all(&[0; 4])?;
    output.write_all(&input_len.to_le_bytes())?;
    output.write_all(&payload_len.to_le_bytes())?;
    output.write_all(&crc.finish().to_le_bytes())?;
    output.flush()?;
    Ok(LzEncodeStats {
        input_bytes: input_len,
        payload_bytes: payload_len,
        artifact_bytes: artifact_len,
    })
}

#[cfg(test)]
fn encode_priced_stream_with_ring(
    input: &mut (impl Read + Seek),
    output: &mut (impl Write + Seek),
    ring_len: usize,
) -> Result<LzEncodeStats, LzStreamError> {
    encode_priced_stream_with_model(
        input,
        output,
        ring_len,
        *MAGIC,
        StandardMatchModel::new(),
        false,
        ParseProfile::Legacy,
    )
}

fn find_candidates<I: PricedInput>(
    input: &mut I,
    position: usize,
    key: Option<u64>,
    table: &ParserTable,
) -> Result<[Candidate; 2], LzStreamError> {
    let mut found = [Candidate::default(); 2];
    let Some(key) = key else {
        return Ok(found);
    };
    let Some(entry) = table.entry(key) else {
        return Ok(found);
    };
    if let Some(newest) = candidate_at(input, position, entry.position)? {
        found[0] = newest;
    }
    if entry.has_previous {
        if let Some(older) = candidate_at(input, position, entry.previous_position)? {
            if older.length > found[0].length {
                if found[0].length == 0 {
                    found[0] = older;
                } else {
                    found[1] = older;
                }
            }
        }
    }
    if found[1].length > found[0].length {
        found.swap(0, 1);
    }
    Ok(found)
}

fn find_indexed_extras(
    input: &mut impl PricedInput,
    position: usize,
    key: Option<u64>,
    table: &ParserTable,
    prefix: Option<&mut LongPrefixTable>,
    shifted_anchor: bool,
    longest: Candidate,
) -> Result<(Candidate, Candidate), LzStreamError> {
    let extra = match prefix {
        Some(prefix) => prefix.find_longer(input, position, key, longest)?,
        None => Candidate::default(),
    };
    let shifted = if shifted_anchor {
        find_shifted_candidate(input, position, key, table)?
            .filter(|found| found.length > longest.length && found.distance != extra.distance)
            .unwrap_or_default()
    } else {
        Candidate::default()
    };
    Ok((extra, shifted))
}

fn find_shifted_candidate(
    input: &mut impl PricedInput,
    position: usize,
    key: Option<u64>,
    table: &ParserTable,
) -> Result<Option<Candidate>, LzStreamError> {
    const SHIFT: u32 = 4;
    let Some(key) = key else {
        return Ok(None);
    };
    let Some(shifted_key) = input.key(position + SHIFT as usize)? else {
        return Ok(None);
    };
    let Some(source) = table
        .entry(shifted_key)
        .and_then(|entry| entry.position.checked_sub(SHIFT))
    else {
        return Ok(None);
    };
    let source_index = usize::try_from(source).expect("source fits usize");
    if position - source_index > MAX_DISTANCE || input.key(source_index)? != Some(key) {
        return Ok(None);
    }
    candidate_at(input, position, source)
}

fn candidate_at<I: PricedInput>(
    input: &mut I,
    position: usize,
    candidate: u32,
) -> Result<Option<Candidate>, LzStreamError> {
    let candidate = usize::try_from(candidate).expect("input position fits usize");
    let Some(distance) = position
        .checked_sub(candidate)
        .filter(|&distance| distance != 0 && distance <= MAX_DISTANCE)
    else {
        return Ok(None);
    };
    let limit = MAX_MATCH.min(input.len() - position);
    let length = input.match_length(position, candidate, limit)?;
    Ok(Some(Candidate {
        length: u32::try_from(length).expect("match length is bounded"),
        distance: u32::try_from(distance).expect("distance is bounded"),
    }))
}

enum LiteralPrices {
    Match8(Match8Model),
    VariableOrder(IntegerVariableOrder),
}

impl LiteralPrices {
    fn bits(&self, byte: u8) -> f64 {
        let (low, high, total) = match self {
            Self::Match8(model) => model.range(byte),
            Self::VariableOrder(model) => model.parser_range(byte),
        };
        f64::from(total).log2() - f64::from(high - low).log2()
    }

    fn update(&mut self, byte: u8) {
        match self {
            Self::Match8(model) => model.update(byte),
            Self::VariableOrder(model) => model.update(byte),
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    Unreached,
    Literal {
        from_literal: bool,
    },
    LiteralRun {
        from: u32,
    },
    Match {
        from: u32,
        from_literal: bool,
        length: u32,
        distance: u32,
    },
}

fn match_lengths(available: usize, bucket_edges: bool) -> impl Iterator<Item = usize> {
    let short_end = available.min(MIN_MATCH + SHORT_LENGTHS - 1);
    let edges = std::iter::successors(bucket_edges.then_some(2 * SHORT_LENGTHS), |power| {
        Some(power * 2)
    })
    .take_while(move |power| MIN_MATCH - 2 + power < available)
    .flat_map(|power| [MIN_MATCH - 2 + power, MIN_MATCH - 1 + power])
    .take_while(move |&length| length < available);
    (MIN_MATCH..=short_end)
        .chain(edges)
        .chain((available > short_end).then_some(available))
}

fn solve_segment(
    start: usize,
    candidates: &[[Candidate; 4]],
    literal_bits: &[f64],
    emitter: &mut Emitter,
    profile: ParseProfile,
) {
    let count = candidates.len();
    if count == 0 {
        return;
    }
    if matches!(profile, ParseProfile::ExactLiteralRuns) {
        solve_literal_runs(start, candidates, literal_bits, emitter);
        return;
    }
    let prices = Prices::new(&emitter.state);
    let literal_start = prices.literal_start();
    let mut literal_cost = vec![f64::INFINITY; count + 1];
    let mut match_cost = vec![f64::INFINITY; count + 1];
    let mut literal_step = vec![Step::Unreached; count + 1];
    let mut match_step = vec![Step::Unreached; count + 1];
    let bucket_edges = matches!(profile, ParseProfile::BucketEdges);
    let price_run = matches!(profile, ParseProfile::LiteralRunPrices);
    initialize_segment_costs(emitter, &mut literal_cost, &mut match_cost, price_run);
    let mut run_length = emitter.literal_length;
    for index in 0..count {
        let bits = literal_bits[index];
        let mut continued = literal_cost[index] + bits;
        if price_run && run_length != 0 {
            continued += prices.literal_extension(run_length);
        }
        let started = match_cost[index] + bits + literal_start;
        let (cost, from_literal) = if continued <= started {
            (continued, true)
        } else {
            (started, false)
        };
        if cost < literal_cost[index + 1] {
            literal_cost[index + 1] = cost;
            literal_step[index + 1] = Step::Literal { from_literal };
            run_length = if from_literal { run_length + 1 } else { 1 };
        }

        let (base, from_literal) = if literal_cost[index] < match_cost[index] {
            (literal_cost[index], true)
        } else {
            (match_cost[index], false)
        };
        relax_matches(
            index,
            &candidates[index],
            (base, from_literal),
            &prices,
            (bucket_edges, emitter.state.structural_types),
            (&mut match_cost, &mut match_step),
        );
    }

    emit_segment(
        start,
        &literal_cost,
        &match_cost,
        &literal_step,
        &match_step,
        emitter,
    );
}

fn solve_literal_runs(
    start: usize,
    candidates: &[[Candidate; 4]],
    literal_bits: &[f64],
    emitter: &mut Emitter,
) {
    let count = candidates.len();
    let prices = Prices::new(&emitter.state);
    let mut prefix = Vec::with_capacity(count + 1);
    prefix.push(0.0);
    for &bits in literal_bits {
        prefix.push(prefix[prefix.len() - 1] + bits);
    }
    let mut literal_cost = vec![f64::INFINITY; count + 1];
    let mut match_cost = vec![f64::INFINITY; count + 1];
    let mut literal_step = vec![Step::Unreached; count + 1];
    let mut match_step = vec![Step::Unreached; count + 1];
    initialize_segment_costs(emitter, &mut literal_cost, &mut match_cost, true);

    let mut minima: Vec<_> = (0..=count.ilog2()).map(|_| VecDeque::new()).collect();
    for index in 0..=count {
        if index != 0 {
            let carried = emitter.literal_length;
            let mut best = if carried == 0 {
                (f64::INFINITY, 0)
            } else {
                let extension = bucket_price(&prices.literal_lengths, carried + index - 1)
                    - bucket_price(&prices.literal_lengths, carried - 1);
                (prefix[index] + extension, 0)
            };
            for (bucket, minimum) in minima.iter_mut().enumerate() {
                let width = 1 << bucket;
                let Some(source) = index.checked_sub(width) else {
                    break;
                };
                let first = index.saturating_sub(2 * width - 1);
                let reduced_cost = match_cost[source] - prefix[source];
                if let Some((cost, from)) = window_minimum(minimum, first, source, reduced_cost) {
                    let total = prefix[index]
                        + prices.types[0]
                        + cost
                        + bucket_price(&prices.literal_lengths, width - 1);
                    if total < best.0 {
                        best = (total, from);
                    }
                }
            }
            literal_cost[index] = best.0;
            literal_step[index] = Step::LiteralRun {
                from: u32::try_from(best.1).expect("segment index fits u32"),
            };
        }
        let Some(found) = candidates.get(index) else {
            break;
        };
        let predecessor = if literal_cost[index] < match_cost[index] {
            (literal_cost[index], true)
        } else {
            (match_cost[index], false)
        };
        relax_matches(
            index,
            found,
            predecessor,
            &prices,
            (false, emitter.state.structural_types),
            (&mut match_cost, &mut match_step),
        );
    }
    emit_segment(
        start,
        &literal_cost,
        &match_cost,
        &literal_step,
        &match_step,
        emitter,
    );
}

fn window_minimum(
    queue: &mut VecDeque<(usize, f64)>,
    first: usize,
    source: usize,
    cost: f64,
) -> Option<(f64, usize)> {
    while queue.front().is_some_and(|&(index, _)| index < first) {
        queue.pop_front();
    }
    if cost.is_finite() {
        while queue.back().is_some_and(|&(_, old)| old > cost) {
            queue.pop_back();
        }
        queue.push_back((source, cost));
    }
    queue.front().map(|&(index, cost)| (cost, index))
}

fn relax_matches(
    index: usize,
    candidates: &[Candidate; 4],
    (base, from_literal): (f64, bool),
    prices: &Prices,
    (bucket_edges, structural_types): (bool, bool),
    (match_cost, match_step): (&mut [f64], &mut [Step]),
) {
    let count = match_cost.len() - 1;
    for candidate in *candidates {
        let available = (candidate.length as usize).min(count - index);
        if available < MIN_MATCH {
            continue;
        }
        let distance = candidate.distance as usize;
        for length in match_lengths(available, bucket_edges) {
            let cost = base + prices.match_cost(length, distance, from_literal, structural_types);
            let end = index + length;
            if cost < match_cost[end] {
                match_cost[end] = cost;
                match_step[end] = Step::Match {
                    from: u32::try_from(index).expect("segment index fits u32"),
                    from_literal,
                    length: u32::try_from(length).expect("match length fits u32"),
                    distance: candidate.distance,
                };
            }
        }
    }
}

fn emit_segment(
    start: usize,
    literal_cost: &[f64],
    match_cost: &[f64],
    literal_step: &[Step],
    match_step: &[Step],
    emitter: &mut Emitter,
) {
    let count = match_cost.len() - 1;
    let mut path = Vec::new();
    let mut index = count;
    let mut in_literal = literal_cost[count] < match_cost[count];
    while index > 0 {
        let step = if in_literal {
            literal_step[index]
        } else {
            match_step[index]
        };
        match step {
            Step::Literal { from_literal } => {
                path.push(step);
                index -= 1;
                in_literal = from_literal;
            }
            Step::LiteralRun { from } => {
                let length = index - from as usize;
                path.extend(std::iter::repeat_n(
                    Step::Literal {
                        from_literal: false,
                    },
                    length,
                ));
                index = from as usize;
                in_literal = false;
            }
            Step::Match {
                from, from_literal, ..
            } => {
                path.push(step);
                index = from as usize;
                in_literal = from_literal;
            }
            Step::Unreached => unreachable!("every segment position is reachable by literals"),
        }
    }
    let position = emit_path(start, path, emitter);
    debug_assert_eq!(position, start + count);
}

fn initialize_segment_costs(
    emitter: &Emitter,
    literal_cost: &mut [f64],
    match_cost: &mut [f64],
    price_run: bool,
) {
    if emitter.literal_length == 0 {
        match_cost[0] = 0.0;
    } else {
        literal_cost[0] = 0.0;
        // A carried run cannot start again to avoid its extension price.
        if !emitter.state.structural_types && !price_run {
            match_cost[0] = 0.0;
        }
    }
}

fn emit_path(start: usize, path: Vec<Step>, emitter: &mut Emitter) -> usize {
    let mut position = start;
    for step in path.into_iter().rev() {
        match step {
            Step::Literal { .. } => {
                emitter.literal(position);
                position += 1;
            }
            Step::Match {
                length, distance, ..
            } => {
                emitter.matched(length as usize, distance as usize);
                position += length as usize;
            }
            Step::Unreached | Step::LiteralRun { .. } => {
                unreachable!("path contains expanded reached steps only")
            }
        }
    }
    position
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::super::{decode_lz_artifact, encode_lz_priced_artifact};
    use super::{
        Block, Emitter, Entry, LongPrefixTable, ParserTable, PricedInput, Prices, SliceInput,
        TABLE_LEN, encode_priced_stream, encode_priced_stream_with_ring, find_shifted_candidate,
        initialize_segment_costs, match_lengths, parse_priced, parse_priced_structural,
    };

    fn noise(length: usize, mut state: u64) -> Vec<u8> {
        (0..length)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state.to_le_bytes()[0]
            })
            .collect()
    }

    #[test]
    fn streaming_key_covers_contiguous_wrapped_and_evicted_bytes() {
        use super::WindowInput;

        let input = noise(600, 17);
        let mut window = WindowInput::new(Cursor::new(&input), input.len(), 256);
        let mut reference = SliceInput(&input);
        for position in [0, 24, 253, 530, 253, 593] {
            assert_eq!(
                window.key(position).unwrap(),
                reference.key(position).unwrap()
            );
        }
    }

    #[test]
    fn deeper_chain_can_reach_past_the_standard_probe_limit() {
        use super::{CHAIN_LIMIT, MatchChain, find_candidates, insert_position};

        let mut bytes = b"abcdefgh12345678".to_vec();
        bytes.extend(b"abcdefgh99999999".repeat(CHAIN_LIMIT));
        let end = bytes.len();
        bytes.extend_from_slice(b"abcdefgh12345678");
        let mut input = SliceInput(&bytes);
        for (probes, expected) in [(CHAIN_LIMIT, 0), (64, 16)] {
            let mut table = ParserTable::new(false);
            let mut chain = MatchChain::new(probes, super::CHAIN_WINDOW);
            for position in (0..end).step_by(16) {
                insert_position(
                    &mut table,
                    Some(&mut chain),
                    input.key(position).unwrap(),
                    position,
                );
            }
            let key = input.key(end).unwrap();
            let [ordinary, _] = find_candidates(&mut input, end, key, &table).unwrap();
            let [found, _] = chain
                .search(
                    &mut input,
                    end,
                    table.entry(key.unwrap()),
                    ordinary,
                    |_, _| {},
                )
                .unwrap();
            assert_eq!(found.length, expected);
        }
    }

    #[test]
    fn wider_chain_finds_a_match_at_its_history_limit() {
        use super::{MatchChain, find_candidates, insert_position};

        let mut bytes = [0; 80];
        for (position, occurrence) in [
            (0, b"abcdefgh12345678"),
            (32, b"abcdefgh99999999"),
            (48, b"abcdefgh00000000"),
            (64, b"abcdefgh12345678"),
        ] {
            bytes[position..position + occurrence.len()].copy_from_slice(occurrence);
        }
        let mut input = SliceInput(&bytes);
        for (window, expected) in [(16, 0), (64, 16)] {
            let mut table = ParserTable::new(false);
            let mut chain = MatchChain::new(64, window);
            for position in [0, 32, 48] {
                let key = input.key(position).unwrap();
                insert_position(&mut table, Some(&mut chain), key, position);
            }
            let key = input.key(64).unwrap();
            let [ordinary, _] = find_candidates(&mut input, 64, key, &table).unwrap();
            let [found, _] = chain
                .search(
                    &mut input,
                    64,
                    table.entry(key.unwrap()),
                    ordinary,
                    |_, _| {},
                )
                .unwrap();
            assert_eq!(found.length, expected);
        }
    }

    #[test]
    fn literal_bucket_minima_match_exhaustive_starts() {
        let reduced = [4.0, 3.0, 3.0, f64::INFINITY, 5.0, -2.0, -2.0, -3.0, 1.0];
        for width in [1, 2, 4, 8] {
            let mut queue = std::collections::VecDeque::new();
            for end in width..=reduced.len() {
                let first = end.saturating_sub(2 * width - 1);
                let last = end - width;
                let expected = (first..=last)
                    .filter(|&index| reduced[index].is_finite())
                    .min_by(|&a, &b| reduced[a].total_cmp(&reduced[b]))
                    .map(|index| (reduced[index].to_bits(), index));
                let actual = super::window_minimum(&mut queue, first, last, reduced[last])
                    .map(|(cost, index)| (cost.to_bits(), index));
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn chain_price_uses_the_cheapest_source_that_covers_the_length() {
        use super::{Candidate, SYMBOLS, select_cheaper_match};

        let mut prices = [12.0; SYMBOLS];
        prices[6] = 0.0;
        prices[2] = 0.0;
        let ordinary = Candidate {
            length: 8,
            distance: 4,
        };
        let longest = Candidate {
            length: 24,
            distance: 128,
        };
        let same_length = Candidate {
            length: 8,
            distance: 64,
        };
        let longer = Candidate {
            length: 12,
            distance: 64,
        };
        let selected = select_cheaper_match(
            &[same_length, longer],
            [ordinary, Candidate::default(), longest],
            &prices,
        );
        assert_eq!((selected.length, selected.distance), (12, 64));
    }

    #[test]
    fn match_chain_finds_a_match_past_the_two_latest_positions() {
        use super::{MatchChain, find_candidates, insert_position};

        let bytes = b"abcdefgh12345678abcdefgh99999999abcdefgh55555555abcdefgh12345678";
        let mut input = SliceInput(bytes);
        let mut table = ParserTable::new(false);
        let mut chain = MatchChain::new(super::CHAIN_LIMIT, super::CHAIN_WINDOW);
        for position in [0, 16, 32] {
            let key = input.key(position).unwrap();
            insert_position(&mut table, Some(&mut chain), key, position);
        }
        let key = input.key(48).unwrap().unwrap();
        let [ordinary, _] = find_candidates(&mut input, 48, Some(key), &table).unwrap();
        assert_eq!(ordinary.length, 8);
        let [found, previous] = chain
            .search(&mut input, 48, table.entry(key), ordinary, |_, _| {})
            .unwrap();
        assert_eq!(previous.length, 0);
        assert_eq!((found.distance, found.length), (48, 16));
    }

    #[test]
    fn match_chain_retains_the_preceding_length_record() {
        use super::{MatchChain, find_candidates, insert_position};

        let bytes =
            b"abcdefgh12345678abcdefgh12349999abcdefgh55555555abcdefgh77777777abcdefgh12345678";
        let mut input = SliceInput(bytes);
        let mut table = ParserTable::new(false);
        let mut chain = MatchChain::new(super::CHAIN_LIMIT, super::CHAIN_WINDOW);
        for position in [0, 16, 32, 48] {
            let key = input.key(position).unwrap();
            insert_position(&mut table, Some(&mut chain), key, position);
        }
        let key = input.key(64).unwrap().unwrap();
        let [ordinary, _] = find_candidates(&mut input, 64, Some(key), &table).unwrap();
        let [longest, previous] = chain
            .search(&mut input, 64, table.entry(key), ordinary, |_, _| {})
            .unwrap();
        assert_eq!((longest.distance, longest.length), (64, 16));
        assert_eq!((previous.distance, previous.length), (48, 12));
    }

    #[test]
    fn shifted_anchor_can_recover_an_older_source() {
        let bytes = b"abcdefgh12345678abcdefgh99999999abcdefgh12345678";
        let mut input = SliceInput(bytes);
        let mut table = ParserTable::new(false);
        for position in 0..32 {
            table.insert(input.key(position).unwrap(), position);
        }
        let first = input.key(32).unwrap();
        let found = find_shifted_candidate(&mut input, 32, first, &table)
            .unwrap()
            .unwrap();
        assert_eq!((found.distance, found.length), (32, 16));
    }

    #[test]
    fn shifted_anchor_requires_the_original_prefix() {
        let bytes = b"zzzzefgh12345678abcdefgh12345678end";
        let mut input = SliceInput(bytes);
        let mut table = ParserTable::new(false);
        for position in 0..16 {
            table.insert(input.key(position).unwrap(), position);
        }
        let first = input.key(16).unwrap();
        assert!(
            find_shifted_candidate(&mut input, 16, first, &table)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn long_prefix_keeps_distinct_continuations_separate() {
        let bytes = b"abcdefgh12345678abcdefgh87654321abcdefgh12345678abcdefghi";
        let mut input = SliceInput(bytes);
        let mut table = LongPrefixTable::new();
        for (position, expected) in [(0, None), (16, None), (32, Some(0)), (48, None)] {
            let first = input.key(position).unwrap();
            assert_eq!(table.record(&mut input, position, first).unwrap(), expected);
        }
    }

    #[test]
    fn long_prefix_checks_the_full_key_on_collision() {
        let prefix = 1_u64.rotate_left(23);
        let bytes = [0_u64, 0, prefix, 1, 0, 0].map(u64::to_be_bytes).concat();
        let mut input = SliceInput(&bytes);
        let mut table = LongPrefixTable::new();
        for position in [0, 16, 32] {
            let first = input.key(position).unwrap();
            assert_eq!(table.record(&mut input, position, first).unwrap(), None);
        }
    }

    #[test]
    fn literal_extension_prices_only_bucket_changes() {
        let prices = Prices::new(&Emitter::new(false).state);
        assert_eq!(prices.literal_extension(2).to_bits(), 0.0_f64.to_bits());
        assert_eq!(prices.literal_extension(3).to_bits(), 1.0_f64.to_bits());
    }

    #[test]
    fn carried_literal_run_can_only_extend_or_end() {
        let mut emitter = Emitter::new(false);
        emitter.literal(0);
        let mut literal_cost = [f64::INFINITY];
        let mut match_cost = [f64::INFINITY];
        initialize_segment_costs(&emitter, &mut literal_cost, &mut match_cost, true);
        assert_eq!(literal_cost[0].to_bits(), 0.0_f64.to_bits());
        assert!(match_cost[0].is_infinite());
    }

    #[test]
    fn adds_bucket_edges_below_the_maximum_without_duplicates() {
        for (available, expected) in [
            (71, vec![]),
            (100, vec![100]),
            (134, vec![134]),
            (135, vec![134, 135]),
            (312, vec![134, 135, 262, 263, 312]),
        ] {
            let lengths: Vec<_> = match_lengths(available, true).skip(64).collect();
            assert_eq!(lengths, expected);
        }
        assert_eq!(
            match_lengths(312, false).skip(64).collect::<Vec<_>>(),
            [312]
        );
    }

    #[test]
    fn bounded_encoder_matches_buffered_artifact() {
        let mut input = Vec::new();
        for round in 0..2_000_u32 {
            input.extend_from_slice(b"bounded priced parsing ");
            input.extend_from_slice(&(round % 61).to_le_bytes());
        }
        input.extend(noise(70_000, 7));
        input.extend_from_slice(&input.clone()[..90_000]);
        let mut output = Cursor::new(Vec::new());
        let stats = encode_priced_stream(&mut Cursor::new(&input), &mut output).unwrap();
        let artifact = output.into_inner();
        assert_eq!(artifact, encode_lz_priced_artifact(&input));
        assert_eq!(stats.artifact_bytes, artifact.len() as u64);
        assert_eq!(
            decode_lz_artifact(&artifact, input.len() as u64).unwrap(),
            input
        );
    }

    #[test]
    fn literal_runs_older_than_the_ring_are_reread() {
        let mut input = noise(300_000, 11);
        let tail = input[299_000..299_600].to_vec();
        input.extend_from_slice(&tail);
        input.extend_from_slice(&tail);
        let mut output = Cursor::new(Vec::new());
        encode_priced_stream_with_ring(&mut Cursor::new(&input), &mut output, 64 * 1024).unwrap();
        let artifact = output.into_inner();
        assert_eq!(artifact, encode_lz_priced_artifact(&input));
        assert_eq!(
            decode_lz_artifact(&artifact, input.len() as u64).unwrap(),
            input
        );
    }

    #[test]
    fn bounded_encoder_handles_empty_and_tiny_inputs() {
        for input in [&b""[..], b"a", b"abcdefgh"] {
            let mut output = Cursor::new(Vec::new());
            encode_priced_stream(&mut Cursor::new(input), &mut output).unwrap();
            assert_eq!(output.into_inner(), encode_lz_priced_artifact(input));
        }
    }

    #[test]
    fn parser_tables_have_equal_entry_storage() {
        assert_eq!(std::mem::size_of::<Entry>(), 24);
        let direct = ParserTable::new(false);
        let associative = ParserTable::new(true);
        let direct_entries = match direct {
            ParserTable::Direct(table) => table.len(),
            ParserTable::Associative(_) => unreachable!(),
        };
        let associative_entries = match associative {
            ParserTable::Associative(table) => table.len() * 2,
            ParserTable::Direct(_) => unreachable!(),
        };
        assert_eq!(direct_entries, TABLE_LEN);
        assert_eq!(associative_entries, TABLE_LEN);
    }

    fn covered(blocks: &[Block]) -> usize {
        blocks
            .iter()
            .map(|block| match *block {
                Block::Literal { length, .. } | Block::Match { length, .. } => length,
            })
            .sum()
    }

    fn assert_valid_parse(input: &[u8], blocks: &[Block]) {
        assert_eq!(covered(blocks), input.len());
        let mut position = 0;
        for block in blocks {
            match *block {
                Block::Literal { start, length } => {
                    assert_eq!(start, position);
                    position += length;
                }
                Block::Match { length, distance } => {
                    assert!(length >= 8 && distance <= position);
                    assert_eq!(
                        input[position - distance..position - distance + length],
                        input[position..position + length]
                    );
                    position += length;
                }
            }
        }
        assert!(
            blocks
                .iter()
                .any(|block| matches!(block, Block::Match { .. }))
        );
    }

    #[test]
    fn priced_parses_cover_input_in_order() {
        let mut input = Vec::new();
        for round in 0..200_u32 {
            input.extend_from_slice(b"the quick brown fox jumps over ");
            input.extend_from_slice(&round.to_le_bytes());
        }
        assert_valid_parse(&input, &parse_priced(&input));
        assert_valid_parse(&input, &parse_priced_structural(&input));
    }

    #[test]
    fn long_runs_cross_segments_and_nice_matches() {
        let mut input = vec![0_u8; 200_000];
        input.extend((0..100_000_u32).map(|value| (value.wrapping_mul(2_654_435_761) >> 24) as u8));
        input.extend_from_slice(&input.clone()[200_000..260_000]);
        let blocks = parse_priced(&input);
        assert_eq!(covered(&blocks), input.len());
        let structural = parse_priced_structural(&input);
        assert_eq!(covered(&structural), input.len());
    }
}
