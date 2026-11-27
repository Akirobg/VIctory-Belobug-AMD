//! Everything specific to the title: its container formats, build
//! identities, and the hooks we place in its code (located by per-build
//! offsets or byte-pattern signatures). What may and may not be stored here
//! is defined in docs/asset-policy.md.

pub mod sgd5;

/// Length of a BLAKE3-256 digest rendered as lowercase or uppercase hex.
const BLAKE3_HEX_LEN: usize = 64;

/// A specific build of the title executable we know how to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownBuild {
    /// Our own label, e.g. "1.0.0 retail".
    pub label: &'static str,
    /// BLAKE3-256 digest of the original executable, 64 hex characters.
    /// Comparison against the input is case-insensitive.
    pub blake3: &'static str,
}

/// Builds we support. Empty until the executable is available.
pub const KNOWN_BUILDS: &[KnownBuild] = &[];

/// Lookup helper, split out so it can be exercised against a controlled
/// registry in tests without touching the shipped `KNOWN_BUILDS`.
fn find<'a>(builds: &'a [KnownBuild], blake3_hex: &str) -> Option<&'a KnownBuild> {
    let hex = blake3_hex.trim();
    // A real digest is exactly 64 hex characters. Rejecting anything else
    // up-front keeps the per-build scan from running on typos or file-read
    // whitespace, and makes the contract explicit at the boundary.
    if hex.len() != BLAKE3_HEX_LEN || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    builds.iter().find(|b| b.blake3.eq_ignore_ascii_case(hex))
}

/// Looks up a build by the BLAKE3 hash of its executable.
///
/// `blake3_hex` is the 64-character hex digest of the executable; it may be
/// uppercase or lowercase, and surrounding whitespace is ignored. Returns
/// `None` if the digest is malformed (wrong length or non-hex characters) or
/// does not match a known build.
#[must_use]
pub fn identify(blake3_hex: &str) -> Option<&'static KnownBuild> {
    find(KNOWN_BUILDS, blake3_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A well-formed BLAKE3-256 digest (of the empty string) and its uppercase
    // form, used so the tests don't depend on the shipped (empty) registry.
    const SAMPLE: &str = "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262";
    const SAMPLE_UPPER: &str = "AF1349B9F5F9A1A6A0404DEA36DCC9499BCB25C9ADC112B7CC9A93CAE41F3262";

    static BUILDS: &[KnownBuild] = &[KnownBuild { label: "test", blake3: SAMPLE }];

    #[test]
    fn finds_known_builds() {
        let b = find(BUILDS, SAMPLE).expect("known build");
        assert_eq!(b.label, "test");
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(find(BUILDS, SAMPLE_UPPER).map(|b| b.label), Some("test"));
    }

    #[test]
    fn trims_surrounding_whitespace() {
        let padded = format!("  {SAMPLE}\n");
        assert!(find(BUILDS, &padded).is_some());
    }

    #[test]
    fn rejects_malformed_digests() {
        assert!(find(BUILDS, "").is_none());
        assert!(find(BUILDS, "   ").is_none());
        assert!(find(BUILDS, "not-a-hash").is_none());
        assert!(find(BUILDS, &"z".repeat(BLAKE3_HEX_LEN)).is_none()); // right length, not hex
        assert!(find(BUILDS, &SAMPLE[..32]).is_none());               // too short
        assert!(find(BUILDS, &format!("{SAMPLE}00")).is_none());      // too long
    }

    #[test]
    fn unknown_valid_digest_yields_none() {
        let other = "0".repeat(BLAKE3_HEX_LEN);
        assert!(find(BUILDS, &other).is_none());
    }

    /// Whatever ships in `KNOWN_BUILDS` must be findable by its own digest.
    /// This stays valid whether the registry is empty (today) or populated.
    #[test]
    fn every_published_build_is_identifiable() {
        for b in KNOWN_BUILDS {
            assert_eq!(identify(b.blake3).map(|x| x.label), Some(b.label));
        }
    }
}
