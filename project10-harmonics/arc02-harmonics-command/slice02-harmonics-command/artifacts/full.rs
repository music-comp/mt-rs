//! Force a real, non-pipe output error on an installed CLI on Unix.
//! Each writer stays full until after its child has exited.
use std::{
    env,
    io::{ErrorKind, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::Command,
};

fn main() {
    let binary = env::args_os().nth(1).expect("provide the installed mt");
    for format in ["table", "md", "json"] {
        let (mut writer, reader) = UnixStream::pair().unwrap();
        writer.set_nonblocking(true).unwrap();
        let bytes = [0; 4096];
        loop {
            match writer.write(&bytes) {
                Ok(0) => panic!("unexpected write zero"),
                Ok(_) => continue,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => panic!("{e}"),
            }
        }
        let result = Command::new(&binary)
            .args([
                "harmonics",
                "A2",
                "--max-partial",
                "2048",
                "--format",
                format,
            ])
            .stdout(OwnedFd::from(writer))
            .output()
            .unwrap();
        drop(reader);
        let message = String::from_utf8(result.stderr).unwrap();
        assert_eq!(result.status.code(), Some(1), "{format} {message}");
        assert!(message.starts_with("error: "), "{format} {message}");
        println!("{format} returned status 1 and {}", message.trim());
    }
}
