use crate::config::ProfileConfig;
use chrono::{DateTime, Duration, Utc};
use domain::{ItArea, LocationScope, MatchLevel, RawJob, WorkMode};
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchDecision {
    Accepted(MatchEvaluation),
    Rejected { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchEvaluation {
    pub location_scope: LocationScope,
    pub location_label: String,
    pub work_mode: WorkMode,
    pub area: ItArea,
    pub match_level: MatchLevel,
    pub fit_score: u8,
    pub matched_skills: Vec<String>,
    pub req_summary: String,
    pub match_reason: String,
    pub is_last_24h: bool,
}

/// Evaluates a raw job 100% deterministically against `contracts/profile.toml`.
pub fn evaluate_job(job: &RawJob, cfg: &ProfileConfig, now: DateTime<Utc>) -> MatchDecision {
    let age = now.signed_duration_since(job.published_at);
    if age > Duration::days(cfg.window.max_age_days) {
        return MatchDecision::Rejected {
            reason: format!("older_than_{}_days", cfg.window.max_age_days),
        };
    }

    let title_lower = job.title.to_lowercase();
    let full_lower = format!(
        "{} {} {} {}",
        job.title, job.company, job.location_raw, job.description_text
    )
    .to_lowercase();

    if has_excluded_seniority(&title_lower, &cfg.filters.exclude_seniority_keywords) {
        return MatchDecision::Rejected {
            reason: "excluded_seniority".into(),
        };
    }

    if !has_internship_signal(&full_lower, &cfg.filters.include_level_keywords) {
        return MatchDecision::Rejected {
            reason: "not_internship_or_entry".into(),
        };
    }

    if requires_graduation_before(&full_lower, cfg.candidate.min_accepted_graduation_year) {
        return MatchDecision::Rejected {
            reason: format!(
                "graduation_before_{}",
                cfg.candidate.min_accepted_graduation_year
            ),
        };
    }

    let (location_scope, work_mode, location_label) = detect_location(job, &full_lower, cfg);
    if location_scope == LocationScope::Other {
        return MatchDecision::Rejected {
            reason: "outside_geographic_scope".into(),
        };
    }

    let mut score: u16 = 20; // base score for passing all hard internship gates
    let mut matched_skills: Vec<String> = Vec::new();
    let mut area_hits = [0u16; 4]; // dev, infra_devops, support, data_ai

    for skill in &cfg.skills {
        if skill
            .aliases
            .iter()
            .any(|alias| contains_term(&full_lower, &alias.to_lowercase()))
        {
            score += u16::from(skill.weight);
            matched_skills.push(skill.name.clone());
            match skill.area.as_str() {
                "dev" => area_hits[0] += u16::from(skill.weight),
                "infra_devops" => area_hits[1] += u16::from(skill.weight),
                "support" => area_hits[2] += u16::from(skill.weight),
                "data_ai" => area_hits[3] += u16::from(skill.weight),
                _ => {}
            }
        }
    }

    if matched_skills.is_empty() && !has_it_domain_signal(&full_lower) {
        return MatchDecision::Rejected {
            reason: "not_it_domain".into(),
        };
    }

    let mut reasons: Vec<String> = matched_skills.iter().take(3).cloned().collect();

    if location_scope == LocationScope::MariliaRegion {
        score += u16::from(cfg.bonuses.regional_marilia_bonus);
        reasons.push(location_label.clone());
    }
    if contains_term(&full_lower, "ads")
        || full_lower.contains("análise e desenvolvimento")
        || full_lower.contains("analise e desenvolvimento")
        || contains_term(&full_lower, "unimar")
    {
        score += u16::from(cfg.bonuses.unimar_or_ads_bonus);
    }
    if contains_term(&full_lower, "ai-900") || contains_term(&full_lower, "docker") {
        score += u16::from(cfg.bonuses.certification_bonus);
    }

    let fit_score = score.min(100) as u8;
    let match_level = if fit_score >= cfg.thresholds.high_min_score {
        MatchLevel::Alto
    } else if fit_score >= cfg.thresholds.medium_min_score {
        MatchLevel::Medio
    } else {
        MatchLevel::Baixo
    };

    let area = pick_area(area_hits);
    let req_summary = if matched_skills.is_empty() {
        "Estágio TI (requisitos gerais)".into()
    } else {
        matched_skills
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    };

    let match_reason = if reasons.is_empty() {
        format!("Match: Estágio TI ({location_label})")
    } else {
        format!("Match: {}", reasons.join(" + "))
    };

    let is_last_24h = age <= Duration::hours(cfg.window.priority_hours);

    MatchDecision::Accepted(MatchEvaluation {
        location_scope,
        location_label,
        work_mode,
        area,
        match_level,
        fit_score,
        matched_skills,
        req_summary,
        match_reason,
        is_last_24h,
    })
}

fn has_excluded_seniority(title_lower: &str, keywords: &[String]) -> bool {
    keywords
        .iter()
        .any(|kw| contains_term(title_lower, &kw.to_lowercase()))
}

fn has_internship_signal(text_lower: &str, keywords: &[String]) -> bool {
    keywords
        .iter()
        .any(|kw| contains_term(text_lower, &kw.to_lowercase()))
}

fn requires_graduation_before(text_lower: &str, min_year: u16) -> bool {
    static GRAD_RE: OnceLock<Regex> = OnceLock::new();
    let re = GRAD_RE.get_or_init(|| {
        Regex::new(
            r"(?:formatura|formação|conclusão|conclusao|graduação|graduacao)[^.\n]{0,30}?(20\d{2})",
        )
        .expect("valid graduation regex")
    });

    for caps in re.captures_iter(text_lower) {
        if let Some(m) = caps.get(1)
            && let Ok(year) = m.as_str().parse::<u16>()
            && year < min_year
        {
            return true;
        }
    }
    false
}

fn detect_location(
    job: &RawJob,
    full_lower: &str,
    cfg: &ProfileConfig,
) -> (LocationScope, WorkMode, String) {
    let loc_lower = job.location_raw.to_lowercase();
    let hint_lower = job
        .region_hint
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();

    let is_remote = loc_lower.contains("remoto")
        || loc_lower.contains("remote")
        || loc_lower.contains("home office")
        || loc_lower.contains("worldwide")
        || loc_lower.contains("anywhere")
        || loc_lower.contains("latam")
        || loc_lower.contains("latin america")
        || full_lower.contains("100% remoto")
        || full_lower.contains("vaga remota")
        || full_lower.contains("trabalho remoto")
        || full_lower.contains("estágio remoto")
        || full_lower.contains("estagio remoto")
        || full_lower.contains("remoto brasil")
        || full_lower.contains("remoto (brasil)")
        || (loc_lower.contains("brazil") && full_lower.contains("remote"));

    let is_hybrid = loc_lower.contains("híbrido")
        || loc_lower.contains("hibrido")
        || full_lower.contains("modelo híbrido")
        || full_lower.contains("modelo hibrido");

    let matched_city = cfg.location.regional_cities.iter().find(|city| {
        let c = city.to_lowercase();
        loc_lower.contains(&c) || hint_lower.contains(&c) || full_lower.contains(&c)
    });

    if let Some(city) = matched_city {
        let mode = if is_hybrid {
            WorkMode::Hybrid
        } else if is_remote {
            WorkMode::Remote
        } else {
            WorkMode::Onsite
        };
        let label = format!("{}-{}", capitalize_city(city), cfg.location.regional_state);
        return (LocationScope::MariliaRegion, mode, label);
    }

    if is_remote && cfg.location.accept_remote_brazil {
        return (
            LocationScope::RemoteBr,
            WorkMode::Remote,
            "Remoto BR".into(),
        );
    }

    (
        LocationScope::Other,
        WorkMode::Unknown,
        "Outra região".into(),
    )
}

fn capitalize_city(city: &str) -> String {
    city.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().to_string() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn has_it_domain_signal(text_lower: &str) -> bool {
    const IT_SIGNALS: &[&str] = &[
        "ti",
        "t.i.",
        "tecnologia da informação",
        "tecnologia da informacao",
        "desenvolvimento",
        "desenvolvedor",
        "desenvolvedora",
        "software",
        "sistemas",
        "computação",
        "computacao",
        "informática",
        "informatica",
        "programação",
        "programacao",
        "programador",
        "backend",
        "back-end",
        "frontend",
        "front-end",
        "fullstack",
        "full-stack",
        "mobile",
        "devops",
        "sre",
        "infraestrutura",
        "suporte técnico",
        "suporte tecnico",
        "help desk",
        "helpdesk",
        "service desk",
        "dados",
        "inteligência artificial",
        "inteligencia artificial",
        "qa",
        "qualidade de software",
        "segurança da informação",
        "seguranca da informacao",
        "redes",
        "cloud",
        "ads",
        "engenharia de software",
        "ciência da computação",
        "ciencia da computacao",
    ];
    IT_SIGNALS
        .iter()
        .any(|signal| contains_term(text_lower, signal))
}

fn contains_term(haystack: &str, needle: &str) -> bool {
    let needle = needle.trim();
    if needle.is_empty() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let nlen = needle.len();
    let mut start = 0;

    while let Some(rel) = haystack[start..].find(needle) {
        let pos = start + rel;
        let end = pos + nlen;
        let before_ok = pos == 0
            || !haystack[..pos]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
        let after_ok = end == bytes.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if before_ok && after_ok {
            return true;
        }
        start = pos + haystack[pos..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

fn pick_area(hits: [u16; 4]) -> ItArea {
    let max_idx = hits
        .iter()
        .enumerate()
        .max_by_key(|(_, v)| **v)
        .map(|(i, _)| i)
        .unwrap_or(0);
    if hits[max_idx] == 0 {
        return ItArea::OtherIt;
    }
    match max_idx {
        0 => ItArea::Dev,
        1 => ItArea::InfraDevops,
        2 => ItArea::Support,
        3 => ItArea::DataAi,
        _ => ItArea::OtherIt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn load_contract() -> ProfileConfig {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../contracts/profile.toml");
        ProfileConfig::load_from_path(path).expect("profile.toml must load")
    }

    fn sample_job(title: &str, loc: &str, desc: &str) -> RawJob {
        RawJob {
            source_slug: "asserti-mural".into(),
            source_name: "Mural ASSERTI".into(),
            external_id: "1".into(),
            url: "https://asserti.org.br/vaga/1".into(),
            title: title.into(),
            company: "Tray / LWSA".into(),
            location_raw: loc.into(),
            region_hint: None,
            description_text: desc.into(),
            published_at: Utc::now() - Duration::hours(4),
            deadline_at: None,
        }
    }

    #[test]
    fn accepts_high_match_marilia_internship() {
        let cfg = load_contract();
        let job = sample_job(
            "Estágio Desenvolvimento Backend",
            "Marília - SP (Híbrido)",
            "Cursando ADS. Requisitos: Python, FastAPI, PostgreSQL, Docker e Git.",
        );

        let decision = evaluate_job(&job, &cfg, Utc::now());
        match decision {
            MatchDecision::Accepted(eval) => {
                assert_eq!(eval.match_level, MatchLevel::Alto);
                assert_eq!(eval.location_scope, LocationScope::MariliaRegion);
                assert_eq!(eval.work_mode, WorkMode::Hybrid);
                assert!(eval.is_last_24h);
                assert!(eval.fit_score >= 65);
            }
            MatchDecision::Rejected { reason } => panic!("expected accepted, got {reason}"),
        }
    }

    #[test]
    fn rejects_senior_and_pleno_roles() {
        let cfg = load_contract();
        let job = sample_job(
            "Desenvolvedor Python Pleno",
            "Remoto",
            "Vaga remota Brasil com Python e Docker. Estágio opcional não.",
        );
        assert!(matches!(
            evaluate_job(&job, &cfg, Utc::now()),
            MatchDecision::Rejected { reason } if reason == "excluded_seniority"
        ));
    }

    #[test]
    fn rejects_graduation_before_2027() {
        let cfg = load_contract();
        let job = sample_job(
            "Estágio em TI",
            "Remoto",
            "Requisitos: formação prevista em 2026, Python e SQL.",
        );
        assert!(matches!(
            evaluate_job(&job, &cfg, Utc::now()),
            MatchDecision::Rejected { reason } if reason == "graduation_before_2027"
        ));
    }

    #[test]
    fn rejects_other_cities_when_onsite() {
        let cfg = load_contract();
        let job = sample_job(
            "Estágio em Suporte Técnico",
            "Curitiba - PR (Presencial)",
            "Atuação presencial em Curitiba com Linux e suporte técnico.",
        );
        assert!(matches!(
            evaluate_job(&job, &cfg, Utc::now()),
            MatchDecision::Rejected { reason } if reason == "outside_geographic_scope"
        ));
    }

    #[test]
    fn rejects_marilia_general_news_and_non_it_internships() {
        let cfg = load_contract();
        let news = sample_job(
            "ARRECADAÇÃO DE ALIMENTOS - Fundo Social destaca parceria internacional na Corrida da Virada",
            "Marília-SP",
            "O Fundo Social de Marília destacou o apoio interno e internacional no evento.",
        );
        assert!(matches!(
            evaluate_job(&news, &cfg, Utc::now()),
            MatchDecision::Rejected { .. }
        ));

        let nursing = sample_job(
            "Estágio em Enfermagem",
            "Marília - SP (Presencial)",
            "Vaga de estágio presencial em clínica médica em Marília-SP para estudantes de enfermagem.",
        );
        assert!(matches!(
            evaluate_job(&nursing, &cfg, Utc::now()),
            MatchDecision::Rejected { reason } if reason == "not_it_domain"
        ));
    }

    #[test]
    fn accepts_latam_and_worldwide_remote_internships() {
        let cfg = load_contract();
        let job = sample_job(
            "Software Engineering Intern",
            "Worldwide / LATAM",
            "Remote internship working with Python, TypeScript, React, Docker and PostgreSQL.",
        );
        match evaluate_job(&job, &cfg, Utc::now()) {
            MatchDecision::Accepted(eval) => {
                assert_eq!(eval.location_scope, LocationScope::RemoteBr);
                assert_eq!(eval.work_mode, WorkMode::Remote);
                assert_eq!(eval.match_level, MatchLevel::Alto);
            }
            MatchDecision::Rejected { reason } => panic!("expected accepted, got {reason}"),
        }
    }
}
