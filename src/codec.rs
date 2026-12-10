//! Convert text to and from IP address octets.
//!
//! Text can be encoded as EUC-KR or UTF-16LE and packed into fixed-width IPv4
//! or IPv6 addresses. Addresses are decoded by concatenating their octets in
//! the order supplied.

use std::net::{Ipv4Addr, Ipv6Addr};

use encoding_rs::EUC_KR;

/// Encodes text as EUC-KR bytes and packs them into IPv6 addresses.
///
/// Two-byte encoded characters are kept together when moving between
/// addresses. Unused octets in an address are zero-filled. The decoder removes
/// trailing zero octets used as padding.
///
/// Characters not representable in EUC-KR are replaced by the encoding
/// implementation; this function does not report those replacements.
///
/// # Errors
///
/// Returns `"Too long"` if the input exceeds the supported number of chunks.
pub fn cp949_to_ipv6_list(text: &str) -> Result<Vec<Ipv6Addr>, &'static str> {
    let (cow_bytes, _, _) = EUC_KR.encode(text);
    let raw_bytes = cow_bytes.as_ref();

    let mut ipv6_list = Vec::new();
    let mut idx = 0;
    let mut seq: u8 = 0;

    while idx < raw_bytes.len() {
        if seq == u8::MAX && idx + 14 < raw_bytes.len() {
            return Err("Too long");
        }

        let mut payload = [0u8; 16];
        // payload[0] = seq;

        let mut offset = 0;
        while idx < raw_bytes.len() {
            let char_len = if raw_bytes[idx] >= 0x81 { 2 } else { 1 };

            if offset + char_len > 16 {
                break;
            }

            payload[offset..offset + char_len].copy_from_slice(&raw_bytes[idx..idx + char_len]);

            offset += char_len;
            idx += char_len;
        }

        ipv6_list.push(Ipv6Addr::from(payload));
        seq = seq.wrapping_add(1);
    }

    Ok(ipv6_list)
}

/// Encodes text as EUC-KR bytes and packs them into IPv4 addresses.
///
/// Two-byte encoded characters are kept together when moving between
/// addresses. Unused octets in an address are zero-filled. The decoder removes
/// trailing zero octets used as padding.
///
/// Characters not representable in EUC-KR are replaced by the encoding
/// implementation; this function does not report those replacements.
///
/// # Errors
///
/// Returns `"Too long"` if the input exceeds the supported number of chunks.
pub fn cp949_to_ipv4_list(text: &str) -> Result<Vec<Ipv4Addr>, &'static str> {
    let (cow_bytes, _, _) = EUC_KR.encode(text);
    let raw_bytes = cow_bytes.as_ref();

    let mut ipv4_list = Vec::new();
    let mut idx = 0;
    let mut seq: u8 = 0;

    while idx < raw_bytes.len() {
        if seq == u8::MAX && idx + 14 < raw_bytes.len() {
            return Err("Too long");
        }

        let mut payload = [0u8; 4];
        // payload[0] = seq;

        let mut offset = 0;
        while idx < raw_bytes.len() {
            let char_len = if raw_bytes[idx] >= 0x81 { 2 } else { 1 };

            if offset + char_len > 4 {
                break;
            }

            payload[offset..offset + char_len].copy_from_slice(&raw_bytes[idx..idx + char_len]);

            offset += char_len;
            idx += char_len;
        }

        ipv4_list.push(Ipv4Addr::from(payload));
        seq = seq.wrapping_add(1);
    }

    Ok(ipv4_list)
}

/// Decodes IPv6 addresses as EUC-KR text.
///
/// All 16 octets of each address are concatenated in slice order before
/// decoding. Supply addresses in the same order in which they were produced.
/// Invalid or incomplete EUC-KR byte sequences are replaced during decoding.
pub fn ipv6_list_to_cp949(ipv6_list: &[Ipv6Addr]) -> String {
    let mut chunks: Vec<Vec<u8>> = Vec::new();

    for addr in ipv6_list {
        let octets = addr.octets();
        chunks.push(octets.to_vec());
    }

    let mut full_bytes = Vec::new();
    for chunk in chunks {
        full_bytes.extend_from_slice(&chunk);
    }

    while full_bytes.last() == Some(&0) {
        full_bytes.pop();
    }

    let (decoded_cow, _, _) = EUC_KR.decode(&full_bytes);
    decoded_cow.into_owned()
}

/// Decodes IPv4 addresses as EUC-KR text.
///
/// All four octets of each address are concatenated in slice order before
/// decoding. Supply addresses in the same order in which they were produced.
/// Invalid or incomplete EUC-KR byte sequences are replaced during decoding.
pub fn ipv4_list_to_cp949(ipv4_list: &[Ipv4Addr]) -> String {
    let mut chunks: Vec<Vec<u8>> = Vec::new();

    for addr in ipv4_list {
        let octets = addr.octets();
        chunks.push(octets.to_vec());
    }

    let mut full_bytes = Vec::new();
    for chunk in chunks {
        full_bytes.extend_from_slice(&chunk);
    }

    while full_bytes.last() == Some(&0) {
        full_bytes.pop();
    }

    let (decoded_cow, _, _) = EUC_KR.decode(&full_bytes);
    decoded_cow.into_owned()
}

fn utf16le_units(text: &str) -> Vec<Vec<u8>> {
    text.encode_utf16()
        .map(|unit| unit.to_le_bytes().to_vec())
        .collect()
}

fn pack_utf16le_atoms<const WIDTH: usize>(
    atoms: &[Vec<u8>],
) -> Result<Vec<[u8; WIDTH]>, &'static str> {
    let mut chunks = Vec::new();
    let mut idx = 0;

    while idx < atoms.len() {
        if chunks.len() == 256 {
            return Err("Too long");
        }

        let mut payload = [0; WIDTH];
        let mut offset = 0;
        while idx < atoms.len() && offset + atoms[idx].len() <= WIDTH {
            payload[offset..offset + atoms[idx].len()].copy_from_slice(&atoms[idx]);
            offset += atoms[idx].len();
            idx += 1;
        }
        chunks.push(payload);
    }

    Ok(chunks)
}

/// Encodes text as UTF-16LE and packs it into IPv6 addresses.
///
/// UTF-16 code units remain byte-aligned. Surrogate pairs may span adjacent
/// addresses and are reassembled during decoding.
pub fn utf16le_to_ipv6_list(text: &str) -> Result<Vec<Ipv6Addr>, &'static str> {
    pack_utf16le_atoms::<16>(&utf16le_units(text))
        .map(|chunks| chunks.into_iter().map(Ipv6Addr::from).collect())
}

/// Encodes text as UTF-16LE and packs it into IPv4 addresses.
///
/// UTF-16 code units remain byte-aligned. Surrogate pairs may span adjacent
/// addresses and are reassembled during decoding.
pub fn utf16le_to_ipv4_list(text: &str) -> Result<Vec<Ipv4Addr>, &'static str> {
    pack_utf16le_atoms::<4>(&utf16le_units(text))
        .map(|chunks| chunks.into_iter().map(Ipv4Addr::from).collect())
}

fn decode_utf16le_bytes(mut bytes: Vec<u8>) -> String {
    while bytes.len() >= 2 && bytes[bytes.len() - 2..] == [0, 0] {
        bytes.truncate(bytes.len() - 2);
    }

    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Decodes IPv6 addresses as UTF-16LE text, removing trailing zero padding.
pub fn ipv6_list_to_utf16le(ipv6_list: &[Ipv6Addr]) -> String {
    let bytes = ipv6_list.iter().flat_map(|addr| addr.octets()).collect();
    decode_utf16le_bytes(bytes)
}

/// Decodes IPv4 addresses as UTF-16LE text, removing trailing zero padding.
pub fn ipv4_list_to_utf16le(ipv4_list: &[Ipv4Addr]) -> String {
    let bytes = ipv4_list.iter().flat_map(|addr| addr.octets()).collect();
    decode_utf16le_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_round_trip_removes_padding() {
        let text = "안녕하세요";
        let addresses = cp949_to_ipv6_list(text).unwrap();
        assert_eq!(ipv6_list_to_cp949(&addresses), text);
    }

    #[test]
    fn ipv4_round_trip_removes_padding() {
        let text = "테스트";
        let addresses = cp949_to_ipv4_list(text).unwrap();
        assert_eq!(ipv4_list_to_cp949(&addresses), text);
    }

    #[test]
    fn no_padding_remaining_after_ipv4_decode() {
        let addresses = [Ipv4Addr::new(65, 66, 67, 0)];
        assert_eq!(ipv4_list_to_cp949(&addresses), "ABC");
    }

    #[test]
    fn no_padding_remaining_after_ipv6_decode() {
        let addresses = [Ipv6Addr::from([
            65, 66, 67, 68, 69, 70, 71, 72, 0, 0, 0, 0, 0, 0, 0, 0,
        ])];
        assert_eq!(ipv6_list_to_cp949(&addresses), "ABCDEFGH");
    }

    #[test]
    fn utf16le_ipv4_round_trip_preserves_ascii_and_surrogate_pairs() {
        let text = "A🌍B!";
        let addresses = utf16le_to_ipv4_list(text).unwrap();
        assert_eq!(ipv4_list_to_utf16le(&addresses), text);
    }

    #[test]
    fn utf16le_ipv6_round_trip_removes_padding() {
        let text = "Hello, 世界";
        let addresses = utf16le_to_ipv6_list(text).unwrap();
        assert_eq!(ipv6_list_to_utf16le(&addresses), text);
    }
}
