# eip55-checksum

`eip55-checksum` is a small Rust command-line tool that applies EIP-55 mixed-case checksum casing to 20-byte Ethereum hex addresses. It uses only the Rust standard library and includes its own Keccak-256 implementation.

## Quick start

```sh
cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

## Commands

| Command | Purpose |
| --- | --- |
| `checksum <address>` | Print the EIP-55 checksummed form. |
| `verify <address>` | Check that the input already uses the exact checksum casing. |

Both commands accept one or more positional addresses. Use `--stdin` or `--file` to read one address per line; blank lines and lines beginning with `#` are skipped.

## Flags

| Flag | Description |
| --- | --- |
| `--stdin` | Read addresses from standard input. |
| `--file <path>` | Read addresses from a text file using a buffered reader. |
| `--help` | Print usage and exit successfully. |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Every address was processed successfully. |
| `1` | At least one address was invalid or failed verification. |
| `2` | Usage, file, or I/O error. |

## Sample input

```sh
printf '%s\n' \
  0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359 \
  0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed \
  | cargo run -- checksum --stdin
```

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
```

## How it works

The input is lowercased, hashed with Keccak-256, and then each alphabetic hex character is uppercased when the corresponding hash nibble is 8 or greater. Digits are left unchanged.

## Tests

```sh
cargo test
```
