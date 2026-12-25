use core::hash::{BuildHasherDefault, Hasher};

pub(crate) type BuildKeyHasher = BuildHasherDefault<KeyHasher>;

/// A multiply-xorshift hash over 8-byte words. It is cheap on short strings
/// but isn't collision resistant.
#[derive(Default)]
pub(crate) struct KeyHasher(u64);

/// Multiplying only moves bits up, so the shift brings them back down. Without
/// it, a change at the end of one word could be cancelled out by the next word.
fn mix(hash: u64) -> u64 {
    let hash = hash.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    hash ^ (hash >> 32)
}

impl Hasher for KeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        let mut words = bytes.chunks_exact(8);
        for word in &mut words {
            self.0 = mix(self.0 ^ u64::from_le_bytes(word.try_into().unwrap()));
        }
        let tail = words.remainder();
        if !tail.is_empty() {
            let word = tail.iter().fold(0, |word, b| (word << 8) | u64::from(*b));
            self.0 = mix(self.0 ^ word);
        }
    }

    // Mixed once more so that the end of the last word reaches the low bits,
    // which pick the bucket.
    fn finish(&self) -> u64 {
        mix(self.0)
    }
}
