//! FNV-1a, 64 bits: a quick, stable fingerprint, never a secret's. The one
//! copy, for the files' versions (build.rs, which pulls this file in by its
//! path) and the build's name (src/assets.rs). As an islands app on this
//! stack keeps its one `fnv`.

/// A fingerprint fed piece by piece.
pub struct Fnv(u64);

impl Fnv {
    /// Nothing fed yet.
    #[must_use]
    pub const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    /// `bytes` fed on.
    pub fn feed(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    /// The fingerprint of everything fed.
    #[must_use]
    pub const fn finish(&self) -> u64 {
        self.0
    }
}

impl Default for Fnv {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FNV-1a's published values: nothing, and "a".
    #[test]
    fn it_is_fnv_1a() {
        assert_eq!(Fnv::new().finish(), 0xcbf2_9ce4_8422_2325);
        let mut fnv = Fnv::new();
        fnv.feed(b"a");
        assert_eq!(fnv.finish(), 0xaf63_dc4c_8601_ec8c);
    }
}
