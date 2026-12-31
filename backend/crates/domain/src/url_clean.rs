use url::Url;

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "fbclid",
    "gclid",
    "mc_cid",
    "mc_eid",
    "ref",
    "ref_src",
    "trk",
];

/// Strips tracking parameters and fragments to produce a clean, tappable direct URL.
pub fn canonicalize_url(raw: &str) -> String {
    let trimmed = raw.trim();
    let Ok(mut parsed) = Url::parse(trimmed) else {
        return trimmed.to_string();
    };

    let clean_pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| {
            let lower = k.to_ascii_lowercase();
            !lower.starts_with("utm_") && !TRACKING_PARAMS.contains(&lower.as_str())
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    if clean_pairs.is_empty() {
        parsed.set_query(None);
    } else {
        let mut serializer = parsed.query_pairs_mut();
        serializer.clear();
        for (k, v) in clean_pairs {
            serializer.append_pair(&k, &v);
        }
    }
    parsed.set_fragment(None);

    let result = parsed.to_string();
    result.trim_end_matches('?').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_utm_and_tracking_params() {
        let dirty = "https://lwsa.gupy.io/jobs/12345?utm_source=linkedin&utm_medium=social&id=99&fbclid=abc#apply";
        assert_eq!(
            canonicalize_url(dirty),
            "https://lwsa.gupy.io/jobs/12345?id=99"
        );
    }

    #[test]
    fn drops_query_entirely_when_only_tracking() {
        let dirty = "https://asserti.org.br/vaga-ti/?utm_campaign=mural&ref=x";
        assert_eq!(canonicalize_url(dirty), "https://asserti.org.br/vaga-ti/");
    }
}
