use core::hash::{BuildHasherDefault, Hasher};

pub(crate) type BuildFxHasher = BuildHasherDefault<FxHasher>;

const SEED: u64 = 0x517c_c1b7_2722_0a95;

/// The multiply-rotate hash from Firefox and older versions of rustc. It is
/// cheap on short strings but isn't collision resistant.
#[derive(Default)]
pub(crate) struct FxHasher(u64);

impl FxHasher {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(SEED);
    }
}

impl Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        let mut words = bytes.chunks_exact(8);
        for word in &mut words {
            self.add(u64::from_le_bytes(word.try_into().unwrap()));
        }
        for byte in words.remainder() {
            self.add(u64::from(*byte));
        }
    }

    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }

    fn finish(&self) -> u64 {
        // Without this, keys that differ only in the last bytes of a word share
        // their low bits, which are the ones that pick a bucket.
        let hash = (self.0 ^ (self.0 >> 32)).wrapping_mul(SEED);
        hash ^ (hash >> 32)
    }
}
