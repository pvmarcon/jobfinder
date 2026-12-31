use crate::model::{ChannelStatus, JobCard};

/// Formats a single job into the strict mobile-first 3-line scannable block (<= 4 lines).
pub fn format_mobile_card(card: &JobCard) -> String {
    let line1 = format!(
        "- [{}] {} • {} ({})",
        card.match_level.label_pt(),
        card.title.trim(),
        card.company.trim(),
        card.location_label.trim()
    );
    let line2 = format!(
        "- Req.: {} • {}",
        card.req_summary.trim(),
        card.match_reason.trim()
    );
    let line3 = match &card.deadline_label {
        Some(deadline) if !deadline.trim().is_empty() => format!(
            "- Link: {} | {} | Prazo: {}",
            card.url_direct.trim(),
            card.source_name.trim(),
            deadline.trim()
        ),
        _ => format!(
            "- Link: {} | {}",
            card.url_direct.trim(),
            card.source_name.trim()
        ),
    };

    format!("{line1}\n{line2}\n{line3}")
}

/// Formats a list of jobs or returns the mandatory 24h empty-state contract.
pub fn format_mobile_digest(cards: &[JobCard], updated_channels: &[ChannelStatus]) -> String {
    if cards.is_empty() {
        let mut out = String::from("Sem novidades relevantes nas últimas 24h");
        for channel in updated_channels.iter().take(2) {
            out.push_str(&format!("\n- {} — {}", channel.name, channel.public_url));
        }
        return out;
    }

    cards
        .iter()
        .map(format_mobile_card)
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ItArea, LocationScope, MatchLevel, UserActionState, WorkMode};
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn formats_empty_24h_with_at_most_two_channels() {
        let channels = vec![
            ChannelStatus {
                name: "Mural ASSERTI".into(),
                public_url: "https://asserti.org.br/category/vagas/".into(),
                last_success_at: Some(Utc::now()),
            },
            ChannelStatus {
                name: "GitHub backend-br/vagas".into(),
                public_url: "https://github.com/backend-br/vagas/issues".into(),
                last_success_at: Some(Utc::now()),
            },
            ChannelStatus {
                name: "Extra channel ignored".into(),
                public_url: "https://example.com".into(),
                last_success_at: Some(Utc::now()),
            },
        ];

        let digest = format_mobile_digest(&[], &channels);
        assert!(digest.starts_with("Sem novidades relevantes nas últimas 24h"));
        assert!(digest.contains("Mural ASSERTI"));
        assert!(digest.contains("GitHub backend-br/vagas"));
        assert!(!digest.contains("Extra channel ignored"));
    }

    #[test]
    fn formats_compact_three_line_card() {
        let card = JobCard {
            id: Uuid::new_v4(),
            title: "Estágio Backend Python".into(),
            company: "Tray / LWSA".into(),
            location_label: "Marília-SP".into(),
            location_scope: LocationScope::MariliaRegion,
            work_mode: WorkMode::Hybrid,
            area: ItArea::Dev,
            match_level: MatchLevel::Alto,
            fit_score: 84,
            req_summary: "Python, SQL, Git".into(),
            match_reason: "FastAPI + PostgreSQL + Marília-SP".into(),
            matched_skills: vec!["Python".into(), "SQL".into()],
            url_direct: "https://lwsa.gupy.io/jobs/1".into(),
            source_name: "Mural ASSERTI".into(),
            published_at: Utc::now(),
            is_last_24h: true,
            deadline_label: Some("10/01".into()),
            action_state: UserActionState::Inbox,
        };

        let formatted = format_mobile_card(&card);
        assert_eq!(formatted.lines().count(), 3);
        assert!(formatted.contains("[ALTO] Estágio Backend Python • Tray / LWSA (Marília-SP)"));
        assert!(formatted.contains("Prazo: 10/01"));
    }
}
