//! Encode text into IPv4 or IPv6 address octets, or decode address lists.
//!
//! See the repository README for command-line options and examples.

use std::{env, fs, net::IpAddr, process};

use crate::codec::*;

mod codec;

const USAGE: &str = "\
Usage:
  kripconv [OPTIONS] <TEXT>
  kripconv [OPTIONS] --file <PATH>
  kripconv [OPTIONS] --decode <IP_ADDRESS...>
  kripconv [OPTIONS] --decode --file <PATH>

Options:
  -d, --decode       Decode IP addresses to text
  -4, --ipv4, v4     Encode or decode using IPv4
  -6, --ipv6, v6     Encode or decode using IPv6 (default)
  -u, --global,
      --unicode      Encode or decode using UTF-16LE (default: EUC-KR)
  -s, --sp, --space  Separate encoded IP addresses with spaces (default: newline)
  -f, --file <PATH>  Read text or IP addresses from a file
  -h, --help         Print this help message

Examples:
  kripconv \"Hello, world!\"
  kripconv --ipv4 \"안녕하세요\"
  kripconv --decode --ipv6 \"4865:6c6c:6f2c:2077:6f72:6c64:2100::\"
  kripconv --decode --file addresses.txt";

fn print_usage() {
    println!("{USAGE}");
}

fn decode_to_ips(ips: &[IpAddr], use_ipv6: bool, use_utf16le: bool) {
    let restored = if use_ipv6 {
        
        let addresses: Vec<_> = ips
            .iter()
            .filter_map(|ip| match ip {
                IpAddr::V6(addr) => Some(*addr),
                IpAddr::V4(_) => None,
            })
            .collect();
        println!("{:?}", addresses);
        if use_utf16le {
            ipv6_list_to_utf16le(&addresses)
        } else {
            ipv6_list_to_cp949(&addresses)
        }
    } else {
        let addresses: Vec<_> = ips
            .iter()
            .filter_map(|ip| match ip {
                IpAddr::V4(addr) => Some(*addr),
                IpAddr::V6(_) => None,
            })
            .collect();
        if use_utf16le {
            ipv4_list_to_utf16le(&addresses)
        } else {
            ipv4_list_to_cp949(&addresses)
        }
    };
    println!("{}", restored);
}

/// Encodes text using the selected IP address format.
fn encode_to_ips(
    text: &str,
    use_ipv6: bool,
    use_utf16le: bool,
) -> Result<Vec<IpAddr>, &'static str> {
    if use_ipv6 {
        if use_utf16le {
            utf16le_to_ipv6_list(text).map(|ips| ips.into_iter().map(IpAddr::V6).collect())
        } else {
            cp949_to_ipv6_list(text).map(|ips| ips.into_iter().map(IpAddr::V6).collect())
        }
    } else {
        if use_utf16le {
            utf16le_to_ipv4_list(text).map(|ips| ips.into_iter().map(IpAddr::V4).collect())
        } else {
            cp949_to_ipv4_list(text).map(|ips| ips.into_iter().map(IpAddr::V4).collect())
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("Error: no input provided.\n\n{USAGE}");
        process::exit(2);
    }

    let mut is_decode = false;
    let mut use_ipv6 = true;
    let mut use_utf16le = false;
    let mut space_separator = false;
    let mut file_path: Option<String> = None;
    let mut text_args: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].to_lowercase().as_str() {
            "-h" | "--help" => {
                print_usage();
                return;
            }
            "-d" | "--decode" => is_decode = true,
            "v4" | "-4" | "--ipv4" => use_ipv6 = false,
            "v6" | "-6" | "--ipv6" => use_ipv6 = true,
            "-u" | "--global" | "--unicode" => use_utf16le = true,
            "-s" | "--sp" | "--space" => space_separator = true,
            "-f" | "--file" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Error: --file requires a path.\n\n{USAGE}");
                    process::exit(2);
                }
                file_path = Some(args[i].clone());
            },
            _ => text_args.push(args[i].clone())
        }
        i += 1;
    }

    let content = if let Some(path) = file_path {
        match fs::read_to_string(&path) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Read error!: {}", e);
                process::exit(1);
            },
        }
    } else {
        if text_args.is_empty() {
            eprintln!("Error: no text or IP addresses provided.\n\n{USAGE}");
            process::exit(2);
        }
        text_args.join(" ")
    };

    if is_decode {
        let ips: Result<Vec<IpAddr>, _> = content.split_whitespace().map(str::parse).collect();
        match ips {
            Ok(ips) => decode_to_ips(&ips, use_ipv6, use_utf16le),
            Err(err) => {
                eprintln!("Invalid IP address: {}", err);
                process::exit(1);
            },
        }
    } else {
        match encode_to_ips(&content, use_ipv6, use_utf16le) {
            Ok(ips) => {
                let separator = if space_separator { " " } else { "\n" };
                let output = ips
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(separator);
                if !output.is_empty() {
                    println!("{}", output);
                }
            },
            Err(err) => {
                eprintln!("Error: {}", err);
                process::exit(1);
            },
        }
    }
}

