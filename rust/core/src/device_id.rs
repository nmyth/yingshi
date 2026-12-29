//! Anonymous per-install log ID: the first 40 bits of SHA-256(seed) as eight Crockford base32
//! characters, split 4-4. Reading ANDROID_ID and generating a random seed stay on Android.

use sha2::{Digest, Sha256};

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub fn from_seed(seed: &[u8]) -> String {
    let hash = Sha256::digest(seed);
    let mut bits: u64 = 0;
    for byte in hash.iter().take(5) {
        bits = (bits << 8) | (*byte as u64);
    }
    let mut id = String::with_capacity(9);
    for index in (0..8).rev() {
        id.push(ALPHABET[((bits >> (index * 5)) & 31) as usize] as char);
        if index == 4 {
            id.push('-');
        }
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_seed_matches_the_known_hash_prefix() {
        assert_eq!("WERC-8GMR", from_seed(b""));
    }

    #[test]
    fn abc_matches_the_known_hash_prefix() {
        assert_eq!("Q9W1-DFWF", from_seed(b"abc"));
    }

    #[test]
    fn the_id_keeps_the_four_and_four_shape() {
        let id = from_seed(b"ysc-log-device:9774d56d682e549c");
        assert_eq!(9, id.len());
        assert_eq!(b'-', id.as_bytes()[4]);
        assert!(id[..4].bytes().all(|byte| ALPHABET.contains(&byte)));
        assert!(id[5..].bytes().all(|byte| ALPHABET.contains(&byte)));
    }
}
