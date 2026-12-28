mod cli;

use clap::Parser;
use cli::{run, Cli, CliError};
use std::io::{self, Write};
use std::process::ExitCode;

/// Write all output and flush the stream, preserving the original I/O error.
///
/// # Errors
///
/// Returns `CliError::Output` when either writing or flushing fails.
fn write_output(mut out: impl Write, text: &str) -> Result<(), CliError> {
    out.write_all(text.as_bytes()).map_err(CliError::Output)?;
    out.flush().map_err(CliError::Output)
}

fn report_error(error: &dyn std::fmt::Display) {
    let mut stderr = io::stderr().lock();
    let _ = writeln!(stderr, "error: {error}");
    let _ = stderr.flush();
}

fn output_exit_code(error: &CliError) -> ExitCode {
    match error {
        CliError::Output(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        _ => ExitCode::from(1),
    }
}

fn finish_output(result: Result<(), CliError>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let code = output_exit_code(&error);
            if code != ExitCode::SUCCESS {
                report_error(&error);
            }
            code
        }
    }
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            let code = error.exit_code().clamp(0, u8::MAX as i32) as u8;
            if error.use_stderr() {
                // Structural Clap errors keep Clap's status and best-effort diagnostic.
                let _ = error.print();
                let _ = io::stderr().flush();
            } else {
                let printed = error.print().map_err(CliError::Output);
                let flushed = io::stdout().flush().map_err(CliError::Output);
                return finish_output(printed.and(flushed));
            }
            return ExitCode::from(code);
        }
    };

    let output = match run(cli) {
        Ok(output) => output,
        Err(error) => {
            report_error(&error);
            return ExitCode::from(1);
        }
    };

    finish_output(write_output(io::stdout().lock(), &output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    struct FailWriter(io::ErrorKind);

    impl Write for FailWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(self.0, "writer failure"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FlushFailWriter(io::ErrorKind);

    impl Write for FlushFailWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::new(self.0, "flush failure"))
        }
    }

    #[test]
    fn writer_preserves_non_broken_pipe_error_kind() {
        let error = write_output(FailWriter(io::ErrorKind::PermissionDenied), "x").unwrap_err();
        let source = std::error::Error::source(&error).unwrap();
        assert_eq!(
            source.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn writer_preserves_write_broken_pipe() {
        let error = write_output(FailWriter(io::ErrorKind::BrokenPipe), "x").unwrap_err();
        let source = std::error::Error::source(&error).unwrap();
        assert_eq!(
            source.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::BrokenPipe
        );
    }

    #[test]
    fn writer_preserves_and_classifies_flush_failure_kind() {
        for (kind, expected_exit) in [
            (io::ErrorKind::BrokenPipe, ExitCode::SUCCESS),
            (io::ErrorKind::PermissionDenied, ExitCode::from(1)),
        ] {
            let error = write_output(FlushFailWriter(kind), "x").unwrap_err();
            let source = std::error::Error::source(&error).unwrap();
            assert_eq!(source.downcast_ref::<io::Error>().unwrap().kind(), kind);
            assert_eq!(output_exit_code(&error), expected_exit);
        }
    }

    #[test]
    fn only_direct_output_broken_pipe_is_quiet() {
        assert_eq!(
            output_exit_code(&CliError::Output(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "closed stdout",
            ))),
            ExitCode::SUCCESS
        );
        assert_eq!(
            output_exit_code(&CliError::Output(io::Error::new(
                io::ErrorKind::FileTooLarge,
                "stdout limit",
            ))),
            ExitCode::from(1)
        );
    }
    #[test]
    fn harmonics_output_preserves_write_and_flush_failures() {
        let cli = Cli::try_parse_from(["mt", "harmonics", "A2", "--max-partial", "1"]).unwrap();
        let rendered = run(cli).unwrap();
        assert!(rendered.contains("110.000"));
        for error in [
            write_output(FailWriter(io::ErrorKind::PermissionDenied), &rendered).unwrap_err(),
            write_output(FlushFailWriter(io::ErrorKind::PermissionDenied), &rendered).unwrap_err(),
        ] {
            assert_eq!(output_exit_code(&error), ExitCode::from(1));
            assert_eq!(
                std::error::Error::source(&error)
                    .unwrap()
                    .downcast_ref::<io::Error>()
                    .unwrap()
                    .kind(),
                io::ErrorKind::PermissionDenied
            );
        }
    }
}
