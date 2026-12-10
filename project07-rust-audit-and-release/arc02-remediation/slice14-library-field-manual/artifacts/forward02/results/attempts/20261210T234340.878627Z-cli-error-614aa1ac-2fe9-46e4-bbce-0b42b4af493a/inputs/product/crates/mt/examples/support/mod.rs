//! Private argument, MIDI-boundary, and output helpers shared by examples.

use midly::{
    num::{u24, u28, u7},
    Smf,
};
use std::{
    error::Error,
    fmt, io as std_io,
    path::{Path, PathBuf},
    str::FromStr,
};

type BoxError = Box<dyn Error + Send + Sync + 'static>;

#[derive(Debug)]
pub enum ArgumentError {
    MissingValue {
        flag: String,
    },
    UnknownFlag {
        flag: String,
    },
    DuplicateFlag {
        flag: String,
    },
    InvalidValue {
        flag: String,
        value: String,
        reason: String,
        source: Option<BoxError>,
    },
}

impl fmt::Display for ArgumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingValue { flag } => write!(f, "missing value for {flag}"),
            Self::UnknownFlag { flag } => write!(f, "unknown flag {flag}"),
            Self::DuplicateFlag { flag } => write!(f, "duplicate flag {flag}"),
            Self::InvalidValue {
                flag,
                value,
                reason,
                ..
            } => {
                write!(f, "invalid value {value:?} for {flag}: {reason}")
            }
        }
    }
}

impl Error for ArgumentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidValue {
                source: Some(source),
                ..
            } => Some(source.as_ref()),
            Self::MissingValue { .. }
            | Self::UnknownFlag { .. }
            | Self::DuplicateFlag { .. }
            | Self::InvalidValue { source: None, .. } => None,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    Arguments(ArgumentError),
    Domain {
        context: String,
        source: BoxError,
    },
    Output(std_io::Error),
    FileIo {
        operation: &'static str,
        path: PathBuf,
        source: std_io::Error,
    },
    MidiValidation {
        field: &'static str,
        value: u64,
        expected: &'static str,
    },
    MidiEncoding {
        reason: &'static str,
    },
    NoPath,
    ZeroEdgeEndpointMismatch {
        start: [u8; 4],
        end: [u8; 4],
    },
    MovementOverflow,
}

impl fmt::Display for ExampleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arguments(error) => write!(f, "{error}"),
            Self::Domain { context, source } => write!(f, "{context}: {source}"),
            Self::Output(error) => write!(f, "stdout write/flush failed: {error}"),
            Self::FileIo {
                operation,
                path,
                source,
            } => {
                write!(f, "{operation} {:?} failed: {source}", path)
            }
            Self::MidiValidation {
                field,
                value,
                expected,
            } => {
                write!(f, "invalid MIDI {field} {value}; expected {expected}")
            }
            Self::MidiEncoding { reason } => write!(f, "MIDI encoding failed: {reason}"),
            Self::NoPath => f.write_str("no geodesic path exists between the requested endpoints"),
            Self::ZeroEdgeEndpointMismatch { start, end } => write!(
                f,
                "zero-edge path endpoints have different physical MIDI tuples: {start:?} != {end:?}"
            ),
            Self::MovementOverflow => f.write_str("total movement exceeds u64"),
        }
    }
}

impl Error for ExampleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Arguments(error) => Some(error),
            Self::Domain { source, .. } => Some(source.as_ref()),
            Self::Output(error) | Self::FileIo { source: error, .. } => Some(error),
            Self::MidiValidation { .. }
            | Self::MidiEncoding { .. }
            | Self::NoPath
            | Self::ZeroEdgeEndpointMismatch { .. }
            | Self::MovementOverflow => None,
        }
    }
}

/// Read a value without consuming the next flag when this flag is missing.
///
/// # Errors
///
/// Returns `MissingValue` at end-of-input or when the next token is another
/// double-dash flag. A negative numeric token such as `-1` is consumed.
pub fn take_value<I>(args: &mut std::iter::Peekable<I>, flag: &str) -> Result<String, ArgumentError>
where
    I: Iterator<Item = String>,
{
    match args.peek() {
        None => Err(ArgumentError::MissingValue {
            flag: flag.to_owned(),
        }),
        Some(next) if next.starts_with("--") => Err(ArgumentError::MissingValue {
            flag: flag.to_owned(),
        }),
        Some(_) => args.next().ok_or_else(|| ArgumentError::MissingValue {
            flag: flag.to_owned(),
        }),
    }
}

/// Parse a flag value and retain the actual parser error as its source.
///
/// # Errors
///
/// Returns `InvalidValue` with the original text, flag, and parser source.
pub fn parse_value<T>(flag: &str, value: String) -> Result<T, ArgumentError>
where
    T: FromStr,
    T::Err: Error + Send + Sync + 'static,
{
    value
        .parse::<T>()
        .map_err(|source| ArgumentError::InvalidValue {
            flag: flag.to_owned(),
            value,
            reason: source.to_string(),
            source: Some(Box::new(source)),
        })
}

/// Construct a recoverable value error when no underlying parser exists.
pub fn invalid_value(flag: &str, value: &str, reason: impl Into<String>) -> ArgumentError {
    ArgumentError::InvalidValue {
        flag: flag.to_owned(),
        value: value.to_owned(),
        reason: reason.into(),
        source: None,
    }
}

/// Validate a raw MIDI key before constructing midly's masking `u7`.
///
/// # Errors
///
/// Returns `MidiValidation` unless the raw key is 0 through 127.
pub fn midi_key(raw: u16) -> Result<u7, ExampleError> {
    if raw > 127 {
        return Err(ExampleError::MidiValidation {
            field: "key",
            value: u64::from(raw),
            expected: "0..=127",
        });
    }
    Ok(u7::new(raw as u8))
}

/// Validate a positive MIDI note duration before constructing `u28`.
///
/// # Errors
///
/// Returns `MidiValidation` for zero or a value above the 28-bit MIDI limit.
pub fn note_duration(raw: u64) -> Result<u28, ExampleError> {
    if !(1..=0x0fff_ffff).contains(&raw) {
        return Err(ExampleError::MidiValidation {
            field: "note duration",
            value: raw,
            expected: "1..=268435455 ticks",
        });
    }
    Ok(u28::new(raw as u32))
}

/// Validate a tempo payload before constructing `u24`.
///
/// # Errors
///
/// Returns `MidiValidation` unless the microseconds-per-beat value is 1..=0xFFFFFF.
pub fn midi_tempo(raw: u64) -> Result<u24, ExampleError> {
    if !(1..=0x00ff_ffff).contains(&raw) {
        return Err(ExampleError::MidiValidation {
            field: "tempo",
            value: raw,
            expected: "1..=16777215 microseconds per beat",
        });
    }
    Ok(u24::new(raw as u32))
}

/// Convert integer BPM to the exact supported MIDI tempo payload.
///
/// # Errors
///
/// Returns `MidiValidation` outside BPM 4..=60,000,000.
pub fn tempo_for_bpm(bpm: u32) -> Result<u24, ExampleError> {
    if !(4..=60_000_000).contains(&bpm) {
        return Err(ExampleError::MidiValidation {
            field: "BPM",
            value: u64::from(bpm),
            expected: "4..=60000000",
        });
    }
    let micros = 60_000_000_u64 / u64::from(bpm);
    midi_tempo(micros)
}

/// Validate a positive time-signature numerator before narrowing to `u8`.
///
/// # Errors
///
/// Returns `MidiValidation` unless the value fits the MIDI byte field.
pub fn time_signature_numerator(raw: usize) -> Result<u8, ExampleError> {
    if !(1..=u8::MAX as usize).contains(&raw) {
        return Err(ExampleError::MidiValidation {
            field: "time-signature numerator",
            value: raw as u64,
            expected: "1..=255",
        });
    }
    Ok(raw as u8)
}

/// Fully encode a Standard MIDI File in memory before any path is opened.
///
/// # Errors
///
/// Returns the exact midly Vec-writer diagnostic as a source-less
/// `MidiEncoding` error.
pub fn encode_smf(smf: &Smf<'_>) -> Result<Vec<u8>, ExampleError> {
    let mut bytes = Vec::new();
    smf.write(&mut bytes)
        .map_err(|reason| ExampleError::MidiEncoding { reason })?;
    Ok(bytes)
}

/// Write an already validated complete MIDI buffer to the requested path.
///
/// # Errors
///
/// Returns an operation/path-associated error retaining the original I/O error.
pub fn write_midi(path: &Path, bytes: &[u8]) -> Result<(), ExampleError> {
    std::fs::write(path, bytes).map_err(|source| ExampleError::FileIo {
        operation: "write MIDI file",
        path: path.to_path_buf(),
        source,
    })
}

/// Write and flush example output, preserving the original I/O error.
///
/// # Errors
///
/// Returns `Output` when either write or flush fails.
pub fn write_output(mut out: impl std_io::Write, text: &str) -> Result<(), ExampleError> {
    out.write_all(text.as_bytes())
        .map_err(ExampleError::Output)?;
    out.flush().map_err(ExampleError::Output)
}

/// Finish an example's already-computed result, quietly accepting only direct
/// stdout BrokenPipe and reporting all other errors best-effort on stderr.
pub fn finish(result: Result<String, ExampleError>) -> std::process::ExitCode {
    let text = match result {
        Ok(text) => text,
        Err(error) => {
            report_error(&error);
            return std::process::ExitCode::from(1);
        }
    };
    match write_output(std_io::stdout().lock(), &text) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(ExampleError::Output(error)) if error.kind() == std_io::ErrorKind::BrokenPipe => {
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            report_error(&error);
            std::process::ExitCode::from(1)
        }
    }
}

fn report_error(error: &dyn fmt::Display) {
    use std_io::Write as _;
    let mut stderr = std_io::stderr().lock();
    let _ = writeln!(stderr, "error: {error}");
    let _ = stderr.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midi_boundaries_are_checked_before_narrowing() {
        assert_eq!(midi_key(0).unwrap().as_int(), 0);
        assert_eq!(midi_key(127).unwrap().as_int(), 127);
        for key in [128, 255] {
            assert!(matches!(
                midi_key(key),
                Err(ExampleError::MidiValidation { .. })
            ));
        }
        assert!(note_duration(0).is_err());
        assert_eq!(note_duration(0x0fff_ffff).unwrap().as_int(), 0x0fff_ffff);
        assert!(note_duration(0x1000_0000).is_err());
        assert_eq!(midi_tempo(1).unwrap().as_int(), 1);
        assert_eq!(midi_tempo(0x00ff_ffff).unwrap().as_int(), 0x00ff_ffff);
        assert!(midi_tempo(0).is_err());
        assert!(midi_tempo(0x0100_0000).is_err());
        assert_eq!(tempo_for_bpm(4).unwrap().as_int(), 15_000_000);
        assert_eq!(tempo_for_bpm(120).unwrap().as_int(), 500_000);
        assert_eq!(tempo_for_bpm(60_000_000).unwrap().as_int(), 1);
        for bpm in [0, 1, 2, 3, 60_000_001, u32::MAX] {
            assert!(tempo_for_bpm(bpm).is_err(), "accepted bpm {bpm}");
        }
        assert_eq!(time_signature_numerator(255).unwrap(), 255);
        assert!(time_signature_numerator(256).is_err());
    }

    #[test]
    fn argument_value_parser_preserves_next_flag_and_integer_source() {
        let mut args = ["--next".to_owned()].into_iter().peekable();
        assert!(matches!(
            take_value(&mut args, "--bpm"),
            Err(ArgumentError::MissingValue { .. })
        ));
        assert_eq!(args.peek().map(String::as_str), Some("--next"));

        let error = parse_value::<u32>("--bpm", "not-a-number".to_owned()).unwrap_err();
        assert!(Error::source(&error)
            .and_then(|source| source.downcast_ref::<std::num::ParseIntError>())
            .is_some());
        let error = parse_value::<u32>("--bpm", "-1".to_owned()).unwrap_err();
        assert!(matches!(error, ArgumentError::InvalidValue { .. }));
    }

    struct WriteFailure(std_io::ErrorKind);

    impl std_io::Write for WriteFailure {
        fn write(&mut self, _buf: &[u8]) -> std_io::Result<usize> {
            Err(std_io::Error::new(self.0, "write failed"))
        }

        fn flush(&mut self) -> std_io::Result<()> {
            Ok(())
        }
    }

    struct FlushFailure;

    impl std_io::Write for FlushFailure {
        fn write(&mut self, buf: &[u8]) -> std_io::Result<usize> {
            Ok(buf.len())
        }

        fn flush(&mut self) -> std_io::Result<()> {
            Err(std_io::Error::other("flush failed"))
        }
    }

    #[test]
    fn output_write_and_flush_failures_preserve_error_kinds() {
        let error =
            write_output(WriteFailure(std_io::ErrorKind::PermissionDenied), "x").unwrap_err();
        assert_eq!(
            Error::source(&error)
                .unwrap()
                .downcast_ref::<std_io::Error>()
                .unwrap()
                .kind(),
            std_io::ErrorKind::PermissionDenied
        );
        let error = write_output(FlushFailure, "x").unwrap_err();
        assert_eq!(
            Error::source(&error)
                .unwrap()
                .downcast_ref::<std_io::Error>()
                .unwrap()
                .kind(),
            std_io::ErrorKind::Other
        );
    }

    #[test]
    fn path_errors_keep_io_source_and_string_leaves_stay_source_less() {
        let path = std::env::temp_dir();
        let error = write_midi(&path, b"not a file").unwrap_err();
        assert!(matches!(error, ExampleError::FileIo { .. }));
        assert!(Error::source(&error)
            .and_then(|source| source.downcast_ref::<std_io::Error>())
            .is_some());

        let encoding = ExampleError::MidiEncoding { reason: "fixture" };
        assert!(Error::source(&encoding).is_none());
        let invalid = invalid_value("--duration", "bad", "fixture");
        assert!(Error::source(&invalid).is_none());
    }
}
