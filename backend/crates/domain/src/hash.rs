use xxhash_rust::xxh3::xxh3_64;

/// Computes a deterministic 16-hex-char xxhash over normalized lowercase whitespace-collapsed text.
pub fn normalized_hash(title: &str, company: &str, description: &str) -> String {
    let combined = format!("{title} {company} {description}");
    let normalized: String = combined
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ");

    format!("{:016x}", xxh3_64(normalized.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_case_and_extra_whitespace() {
        let h1 = normalized_hash("Estágio  Backend", "Tray", "Python   e SQL");
        let h2 = normalized_hash("estágio backend", "TRAY", "python e sql\n");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 16);
    }
}
