//! Domain-separated, length-prefixed SHA-256 helpers for kernel records.
use sha2::{Digest, Sha256};

/// Hashes an ordered list of UTF-8 fields without delimiter ambiguity.
/// Callers must define a stable field order and version the domain string.
pub fn sha256_fields(domain: &str, fields: &[&str]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"VENICE-KERNEL-DIGEST\0");
    update_field(&mut hasher, domain.as_bytes());
    hasher.update((fields.len() as u64).to_be_bytes());
    for field in fields {
        update_field(&mut hasher, field.as_bytes());
    }
    let digest = hasher.finalize();
    let mut output = String::with_capacity(7 + digest.len() * 2);
    output.push_str("sha256:");
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

fn update_field(hasher: &mut Sha256, value: &[u8]) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_stable_for_same_ordered_fields() {
        assert_eq!(sha256_fields("parameters-v1", &["a", "bc"]),
                   sha256_fields("parameters-v1", &["a", "bc"]));
    }

    #[test]
    fn length_prefix_prevents_delimiter_and_concatenation_ambiguity() {
        assert_ne!(sha256_fields("record-v1", &["ab", "c"]),
                   sha256_fields("record-v1", &["a", "bc"]));
        assert_ne!(sha256_fields("record-v1", &["a|b", "c"]),
                   sha256_fields("record-v1", &["a", "b|c"]));
    }

    #[test]
    fn domain_separation_prevents_cross_type_digest_reuse() {
        assert_ne!(sha256_fields("parameters-v1", &["x"]),
                   sha256_fields("receipt-v1", &["x"]));
    }
}
