use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::Rng;
use sha2::{Digest, Sha256};

/// `Rp 1.200.000`, `Rp 0`, `-Rp 5.000`.
pub fn format_rupiah(v: i64) -> String {
    let digits = v.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if v < 0 { "-" } else { "" };
    format!("{sign}Rp {grouped}")
}

/// 32 random bytes, base64url without padding.
pub fn random_token() -> String {
    let mut buf = [0u8; 32];
    rand::rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(buf)
}

pub fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rupiah_format() {
        assert_eq!(format_rupiah(1_200_000), "Rp 1.200.000");
        assert_eq!(format_rupiah(0), "Rp 0");
        assert_eq!(format_rupiah(-5_000), "-Rp 5.000");
    }
}
