mod checksum;
mod keccak;

use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

use checksum::{checksum_address, verify_address};

const USAGE: &str = "usage: checksum <address>... | verify <address>... | --stdin | --file <path>";

#[derive(Clone, Copy)]
enum Mode {
    Checksum,
    Verify,
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(mut args: Vec<String>) -> Result<u8, String> {
    if args.is_empty() {
        return Err(USAGE.to_string());
    }

    let mode = match args.remove(0).as_str() {
        "checksum" => Mode::Checksum,
        "verify" => Mode::Verify,
        "--help" | "-h" => {
            println!("{USAGE}");
            return Ok(0);
        }
        other => return Err(format!("unknown command: {other}")),
    };

    let mut addresses = Vec::new();
    let mut use_stdin = false;
    let mut file_path = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--stdin" => use_stdin = true,
            "--file" => {
                index += 1;
                if index >= args.len() {
                    return Err("--file requires a path".to_string());
                }
                file_path = Some(args[index].clone());
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(0);
            }
            flag if flag.starts_with("--") => return Err(format!("unknown flag: {flag}")),
            address => addresses.push(address.to_string()),
        }
        index += 1;
    }

    if use_stdin && file_path.is_some() {
        return Err("choose --stdin or --file, not both".to_string());
    }

    let mut failed = false;
    if let Some(path) = file_path {
        let file = File::open(&path).map_err(|error| format!("{path}: {error}"))?;
        failed = process_reader(BufReader::new(file), mode)?;
    } else if use_stdin {
        let stdin = io::stdin();
        failed = process_reader(stdin.lock(), mode)?;
    } else if addresses.is_empty() {
        return Err("no address provided; pass 0x... or --stdin".to_string());
    } else {
        for address in addresses {
            failed |= process_one(&address, mode)?;
        }
    }

    Ok(if failed { 1 } else { 0 })
}

fn process_reader<R: BufRead>(reader: R, mode: Mode) -> Result<bool, String> {
    let mut failed = false;
    for line in reader.lines() {
        let line = line.map_err(|error| format!("read error: {error}"))?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        failed |= process_one(trimmed, mode)?;
    }
    Ok(failed)
}

fn process_one(address: &str, mode: Mode) -> Result<bool, String> {
    match mode {
        Mode::Checksum => match checksum_address(address) {
            Ok(value) => {
                println!("{value}");
                Ok(false)
            }
            Err(error) => {
                eprintln!("invalid address {address}: {error}");
                Ok(true)
            }
        },
        Mode::Verify => match verify_address(address) {
            Ok(true) => {
                println!("ok {address}");
                Ok(false)
            }
            Ok(false) => {
                println!("mismatch {address}");
                Ok(true)
            }
            Err(error) => {
                eprintln!("invalid address {address}: {error}");
                Ok(true)
            }
        },
    }
}
