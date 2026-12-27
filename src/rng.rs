//! The seeded generator: SplitMix64, with text seeds hashed by FNV-1a.

const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

/// A deterministic pseudo-random generator: SplitMix64 (Steele, Lea and Flood, 2014).
///
/// The whole state is one `u64`, and every step is fixed 64-bit wrapping arithmetic, so a
/// seed gives the same sequence on every run and platform. It never reads the clock or
/// system randomness. SplitMix64 is fast and statistically sound for test data, but it is
/// not a cryptographic generator: do not use it for secrets.
///
/// `Rng` is deliberately neither `Clone` nor `Copy`: a silent copy would fork the stream
/// and repeat values. Generators take it as `&mut Rng`.
#[derive(Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// A generator seeded with an integer, which becomes the starting state.
    pub fn from_u64(seed: u64) -> Rng {
        Rng { state: seed }
    }

    /// A generator seeded with text: the seed is the FNV-1a 64-bit hash of its UTF-8 bytes.
    pub fn from_text(seed: &str) -> Rng {
        Rng::from_u64(fnv1a(seed))
    }

    /// A generator seeded the way the CLI reads `--seed`: text made only of ASCII digits
    /// that fits in a `u64` is that integer (so `"42"` and `42` agree), and anything else,
    /// including digits that overflow a `u64`, is hashed as text.
    pub fn from_seed(seed: &str) -> Rng {
        if !seed.is_empty() && seed.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = seed.parse::<u64>() {
                return Rng::from_u64(n);
            }
        }
        Rng::from_text(seed)
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniform integer in `0..n`, without modulo bias: it draws again when a value lands
    /// in the short tail of the 64-bit range that would favor small results.
    ///
    /// # Panics
    ///
    /// Panics when `n` is 0.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "Rng::below needs n > 0");
        // (2^64 - n) mod n: values below this would favor small results.
        let threshold = n.wrapping_neg() % n;
        loop {
            let x = self.next_u64();
            if x >= threshold {
                return x % n;
            }
        }
    }

    /// A uniform integer in `lo..=hi`.
    ///
    /// # Panics
    ///
    /// Panics when `lo > hi`.
    pub fn between(&mut self, lo: u64, hi: u64) -> u64 {
        assert!(lo <= hi, "Rng::between needs lo <= hi");
        let span = hi - lo;
        if span == u64::MAX {
            return self.next_u64();
        }
        lo + self.below(span + 1)
    }

    /// One item of `xs`, chosen uniformly.
    ///
    /// # Panics
    ///
    /// Panics when `xs` is empty.
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        assert!(!xs.is_empty(), "Rng::pick needs a non-empty slice");
        // A slice never holds more than u64::MAX items, and the result is below its length.
        &xs[self.below(xs.len() as u64) as usize]
    }
}

/// The FNV-1a 64-bit hash of the UTF-8 bytes of `s`.
pub fn fnv1a(s: &str) -> u64 {
    s.bytes().fold(FNV_OFFSET, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(FNV_PRIME)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_matches_the_published_reference_outputs() {
        // Reference values from the SplitMix64 reference implementation (seeds 0 and 1234567).
        let mut a = Rng::from_u64(0);
        assert_eq!(a.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(a.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(a.next_u64(), 0x06C4_5D18_8009_454F);
        let mut b = Rng::from_u64(1_234_567);
        assert_eq!(b.next_u64(), 6_457_827_717_110_365_317);
        assert_eq!(b.next_u64(), 3_203_168_211_198_807_973);
        assert_eq!(b.next_u64(), 9_817_491_932_198_370_423);
    }

    #[test]
    fn text_seeds_hash_with_fnv1a_and_digit_seeds_are_integers() {
        assert_eq!(fnv1a(""), 0xCBF2_9CE4_8422_2325);
        assert_eq!(fnv1a("demo"), 0xA5E4_1B67_4276_D396);
        assert_eq!(
            Rng::from_seed("42").next_u64(),
            Rng::from_u64(42).next_u64()
        );
        assert_eq!(
            Rng::from_seed("demo").next_u64(),
            Rng::from_text("demo").next_u64()
        );
        // A number too large for u64 falls back to hashing its text.
        assert_eq!(
            Rng::from_seed("99999999999999999999").next_u64(),
            Rng::from_text("99999999999999999999").next_u64()
        );
        assert_eq!(
            Rng::from_seed("18446744073709551615"),
            Rng::from_u64(u64::MAX)
        );
        // "-1" and "+1" are not all digits, so they are text.
        assert_eq!(Rng::from_seed("-1"), Rng::from_text("-1"));
        assert_eq!(Rng::from_seed("+1"), Rng::from_text("+1"));
        assert_eq!(Rng::from_seed(""), Rng::from_text(""));
        // Leading zeros still read as the integer.
        assert_eq!(Rng::from_seed("007"), Rng::from_u64(7));
    }

    #[test]
    fn below_and_between_stay_in_range_and_reach_both_ends() {
        let mut r = Rng::from_u64(7);
        let (mut saw_lo, mut saw_hi) = (false, false);
        for _ in 0..2000 {
            let x = r.between(3, 9);
            assert!((3..=9).contains(&x));
            saw_lo |= x == 3;
            saw_hi |= x == 9;
            assert_eq!(r.below(1), 0);
        }
        assert!(saw_lo && saw_hi);
        let mut full = Rng::from_u64(1);
        assert_eq!(full.between(0, u64::MAX), Rng::from_u64(1).next_u64());
    }

    #[test]
    fn below_rejects_the_biased_tail() {
        // For n = 2^63 + 1 the threshold is 2^63 - 1, so the first draw from seed 0
        // (0xE220..., above it) is kept, and a draw below it would be skipped.
        let n = (1u64 << 63) + 1;
        let mut r = Rng::from_u64(0);
        assert_eq!(r.below(n), 0xE220_A839_7B1D_CDAF % n);
        // Seed 1234567 starts with two draws below the threshold, so both are rejected
        // and the third is used.
        let mut r = Rng::from_u64(1_234_567);
        assert_eq!(r.below(n), 9_817_491_932_198_370_423 % n);
    }

    #[test]
    #[should_panic]
    fn below_zero_panics() {
        Rng::from_u64(0).below(0);
    }

    #[test]
    #[should_panic]
    fn between_reversed_panics() {
        Rng::from_u64(0).between(2, 1);
    }
}
