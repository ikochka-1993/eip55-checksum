#[path = "../src/keccak.rs"]
mod keccak;
#[path = "../src/checksum.rs"]
mod checksum;

use checksum::{checksum_address, verify_address, AddressError};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn keccak_empty_input_vector() {
    assert_eq!(
        hex(&keccak::keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn checksums_eip55_examples() {
    let cases = [
        (
            "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        ),
        (
            "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed",
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        ),
        (
            "0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb",
            "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(checksum_address(input).unwrap(), expected);
    }
}

#[test]
fn rejects_missing_prefix() {
    assert_eq!(
        checksum_address("fb6916095ca1df60bb79ce92ce3ea74c37c5d359"),
        Err(AddressError::MissingPrefix)
    );
}

#[test]
fn rejects_bad_length_and_non_hex() {
    assert_eq!(checksum_address("0x1234"), Err(AddressError::BadLength(4)));
    assert_eq!(
        checksum_address("0xzz6916095ca1df60bb79ce92ce3ea74c37c5d359"),
        Err(AddressError::NonHex('z'))
    );
}

#[test]
fn verifies_exact_casing() {
    assert!(verify_address("0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359").unwrap());
    assert!(!verify_address("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap());
}
