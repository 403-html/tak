use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::{env, process::ExitCode};

use tak_tensor::{
    decode_lz_phase_stream, decode_lz_stream, decode_lz_structural_stream,
    decode_lz_variable_order_stream, encode_lz_phase_stream, encode_lz_priced_artifact,
    encode_lz_priced_stream, encode_lz_stream, encode_lz_structural_stream,
    encode_lz_two_candidate_stream, encode_lz_variable_order_bucket_edges_stream,
    encode_lz_variable_order_chain_price_stream, encode_lz_variable_order_chain_shorter_stream,
    encode_lz_variable_order_combined_search_stream, encode_lz_variable_order_deep_chain_stream,
    encode_lz_variable_order_exact_runs_stream, encode_lz_variable_order_literal_run_stream,
    encode_lz_variable_order_long_prefix_stream, encode_lz_variable_order_match_chain_stream,
    encode_lz_variable_order_repriced_stream, encode_lz_variable_order_shifted_anchor_stream,
    encode_lz_variable_order_stream, encode_lz_variable_order_wide_chain_stream,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tak-lz-stream: error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, input, output] if command == "encode" => encode(input, output),
        [command, input, output] if command == "encode-two" => encode_two(input, output),
        [command, input, output] if command == "encode-priced" => encode_priced(input, output),
        [command, input, output] if command == "encode-priced-bounded" => {
            encode_priced_bounded(input, output)
        }
        [command, input, output] if command == "encode-phase" => encode_phase(input, output),
        [command, input, output]
            if matches!(command.as_str(), "encode-structural" | "encode-variable-order" | "encode-variable-order-repriced" | "encode-variable-order-bucket-edges" | "encode-variable-order-literal-run" | "encode-variable-order-long-prefix" | "encode-variable-order-shifted-anchor" | "encode-variable-order-combined-search" | "encode-variable-order-match-chain" | "encode-variable-order-chain-shorter" | "encode-variable-order-chain-price" | "encode-variable-order-exact-runs" | "encode-variable-order-deep-chain" | "encode-variable-order-wide-chain") =>
        {
            encode_structural(input, output, command)
        }
        [command, input, output, option, limit]
            if command == "decode" && option == "--max-output" =>
        {
            let limit = limit
                .parse::<u64>()
                .map_err(|_| "max-output must be a nonnegative integer")?;
            decode(input, output, limit)
        }
        [command, input, output, option, limit]
            if command == "decode-phase" && option == "--max-output" =>
        {
            let limit = limit
                .parse::<u64>()
                .map_err(|_| "max-output must be a nonnegative integer")?;
            decode_phase(input, output, limit)
        }
        [command, input, output, option, limit, offset_option, offset]
            if command == "decode-variable-order" && option == "--max-output" && offset_option == "--offset" =>
        {
            let limit = limit.parse::<u64>().map_err(|_| "invalid output limit")?;
            let offset = offset.parse::<u64>().map_err(|_| "invalid payload offset")?;
            decode_variable_order_at(input, output, limit, offset)
        }
        [command, input, output, option, limit]
            if matches!(command.as_str(), "decode-structural" | "decode-variable-order")
                && option == "--max-output" =>
        {
            let limit = limit
                .parse::<u64>()
                .map_err(|_| "max-output must be a nonnegative integer")?;
            decode_structural(input, output, limit, command == "decode-variable-order")
        }
        _ => {
            Err(
                "expected encode INPUT OUTPUT, encode-two INPUT OUTPUT, encode-priced INPUT OUTPUT, encode-priced-bounded INPUT OUTPUT, encode-phase INPUT OUTPUT, encode-structural INPUT OUTPUT, encode-variable-order[-repriced|-bucket-edges|-literal-run|-long-prefix|-shifted-anchor|-combined-search|-match-chain|-chain-shorter|-chain-price|-exact-runs|-deep-chain|-wide-chain] INPUT OUTPUT, decode INPUT OUTPUT --max-output BYTES, decode-phase INPUT OUTPUT --max-output BYTES, decode-structural INPUT OUTPUT --max-output BYTES, or decode-variable-order INPUT OUTPUT --max-output BYTES [--offset BYTES]"
                    .to_owned(),
            )
        }
    }
}

fn encode_two(input: &str, output: &str) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    encode_lz_two_candidate_stream(input, output)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn encode_priced(input: &str, output: &str) -> Result<(), String> {
    require_new_output(output)?;
    let input = std::fs::read(input).map_err(|error| error.to_string())?;
    if u32::try_from(input.len()).is_err() {
        return Err("input must not exceed 4294967295 bytes".to_owned());
    }
    let artifact = encode_lz_priced_artifact(&input);
    let mut output = create_new(output)?;
    output
        .write_all(&artifact)
        .and_then(|()| output.flush())
        .map_err(|error| error.to_string())
}

fn encode_priced_bounded(input: &str, output: &str) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    encode_lz_priced_stream(input, output)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn encode(input: &str, output: &str) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    encode_lz_stream(input, output)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn encode_phase(input: &str, output: &str) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    encode_lz_phase_stream(input, output)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn encode_structural(input: &str, output: &str, command: &str) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    let result = match command {
        "encode-variable-order-bucket-edges" => {
            encode_lz_variable_order_bucket_edges_stream(input, output)
        }
        "encode-variable-order-exact-runs" => {
            encode_lz_variable_order_exact_runs_stream(input, output)
        }
        "encode-variable-order-literal-run" => {
            encode_lz_variable_order_literal_run_stream(input, output)
        }
        "encode-variable-order-long-prefix" => {
            encode_lz_variable_order_long_prefix_stream(input, output)
        }
        "encode-variable-order-shifted-anchor" => {
            encode_lz_variable_order_shifted_anchor_stream(input, output)
        }
        "encode-variable-order-combined-search" => {
            encode_lz_variable_order_combined_search_stream(input, output)
        }
        "encode-variable-order-chain-price" => {
            encode_lz_variable_order_chain_price_stream(input, output)
        }
        "encode-variable-order-chain-shorter" => {
            encode_lz_variable_order_chain_shorter_stream(input, output)
        }
        "encode-variable-order-deep-chain" => {
            encode_lz_variable_order_deep_chain_stream(input, output)
        }
        "encode-variable-order-wide-chain" => {
            encode_lz_variable_order_wide_chain_stream(input, output)
        }
        "encode-variable-order-match-chain" => {
            encode_lz_variable_order_match_chain_stream(input, output)
        }
        "encode-variable-order-repriced" => encode_lz_variable_order_repriced_stream(input, output),
        "encode-variable-order" => encode_lz_variable_order_stream(input, output),
        _ => encode_lz_structural_stream(input, output),
    };
    result.map(|_| ()).map_err(|error| error.to_string())
}

fn decode(input: &str, output: &str, max_output: u64) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    decode_lz_stream(input, output, max_output)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn decode_phase(input: &str, output: &str, max_output: u64) -> Result<(), String> {
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    decode_lz_phase_stream(input, output, max_output)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn decode_structural(
    input: &str,
    output: &str,
    max_output: u64,
    variable_order: bool,
) -> Result<(), String> {
    if variable_order && output == "-" {
        let input = File::open(input).map_err(|error| error.to_string())?;
        return decode_lz_variable_order_stream(input, std::io::stdout().lock(), max_output)
            .map(|_| ())
            .map_err(|error| error.to_string());
    }
    require_new_output(output)?;
    let input = File::open(input).map_err(|error| error.to_string())?;
    let output = create_new(output)?;
    let result = if variable_order {
        decode_lz_variable_order_stream(input, output, max_output)
    } else {
        decode_lz_structural_stream(input, output, max_output)
    };
    result.map(|_| ()).map_err(|error| error.to_string())
}

fn decode_variable_order_at(
    input: &str,
    output: &str,
    limit: u64,
    offset: u64,
) -> Result<(), String> {
    let file = File::open(input).map_err(|error| error.to_string())?;
    let payload = ArtifactSuffix::new(file, offset).map_err(|error| error.to_string())?;
    let result = if output == "-" {
        decode_lz_variable_order_stream(payload, io::stdout().lock(), limit)
    } else {
        require_new_output(output)?;
        decode_lz_variable_order_stream(payload, create_new(output)?, limit)
    };
    result.map(|_| ()).map_err(|error| error.to_string())
}

struct ArtifactSuffix<R> {
    source: R,
    offset: u64,
    length: u64,
    position: u64,
}

impl<R: Seek> ArtifactSuffix<R> {
    fn new(mut source: R, offset: u64) -> io::Result<Self> {
        let length = source
            .seek(SeekFrom::End(0))?
            .checked_sub(offset)
            .ok_or_else(|| io::Error::other("payload offset exceeds file size"))?;
        source.seek(SeekFrom::Start(offset))?;
        Ok(Self {
            source,
            offset,
            length,
            position: 0,
        })
    }
}

impl<R: Read> Read for ArtifactSuffix<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let available = self.length.saturating_sub(self.position);
        let limit = usize::try_from(available)
            .unwrap_or(usize::MAX)
            .min(out.len());
        let count = self.source.read(&mut out[..limit])?;
        self.position += count as u64;
        Ok(count)
    }
}

impl<R: Seek> Seek for ArtifactSuffix<R> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        let logical = match position {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self.length.checked_add_signed(delta),
        };
        let (logical, physical) = logical
            .and_then(|logical| Some((logical, self.offset.checked_add(logical)?)))
            .ok_or_else(|| io::Error::other("invalid payload seek"))?;
        self.source.seek(SeekFrom::Start(physical))?;
        self.position = logical;
        Ok(logical)
    }
}

fn require_new_output(path: &str) -> Result<(), String> {
    if Path::new(path).exists() {
        return Err("output already exists".to_owned());
    }
    Ok(())
}

fn create_new(path: &str) -> Result<BufWriter<File>, String> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    Ok(BufWriter::new(file))
}

#[cfg(test)]
mod tests {
    use super::{
        ArtifactSuffix, Read, Seek, SeekFrom, decode_lz_variable_order_stream,
        encode_lz_variable_order_stream,
    };
    use std::io::Cursor;

    #[test]
    fn embedded_extent_and_seeks_are_relative() {
        let bytes = b"prefixpayload";
        assert!(ArtifactSuffix::new(Cursor::new(bytes), 14).is_err());
        let mut view = ArtifactSuffix::new(Cursor::new(bytes), 6).unwrap();
        assert_eq!(view.seek(SeekFrom::End(0)).unwrap(), 7);
        assert!(view.seek(SeekFrom::End(-8)).is_err());
        assert!(view.seek(SeekFrom::Start(u64::MAX)).is_err());
        assert_eq!(view.seek(SeekFrom::Current(-7)).unwrap(), 0);
        let mut restored = Vec::new();
        view.read_to_end(&mut restored).unwrap();
        assert_eq!(restored, b"payload");
    }

    #[test]
    fn embedded_tk32_uses_normal_length_and_stream_checks() {
        let input = b"one two three one two three";
        let mut inner = Cursor::new(Vec::new());
        encode_lz_variable_order_stream(Cursor::new(input), &mut inner).unwrap();
        let prefix = b"wrapper prefix";
        let embedded = [prefix.as_slice(), inner.get_ref()].concat();
        let suffix = || ArtifactSuffix::new(Cursor::new(&embedded), prefix.len() as u64).unwrap();
        let limit = input.len() as u64;
        let mut output = Vec::new();
        decode_lz_variable_order_stream(suffix(), &mut output, limit).unwrap();
        assert_eq!(output, input);
        assert!(decode_lz_variable_order_stream(suffix(), Vec::new(), limit - 1).is_err());
        let truncated = ArtifactSuffix::new(
            Cursor::new(&embedded[..embedded.len() - 1]),
            prefix.len() as u64,
        )
        .unwrap();
        assert!(decode_lz_variable_order_stream(truncated, Vec::new(), limit).is_err());
    }
}
