use domain::{ItArea, LocationScope, MatchLevel, UserActionState, WorkMode};

pub fn scope_to_str(s: LocationScope) -> &'static str {
    match s {
        LocationScope::RemoteBr => "remote_br",
        LocationScope::MariliaRegion => "marilia_region",
        LocationScope::Other => "other",
    }
}

pub fn str_to_scope(s: &str) -> LocationScope {
    match s {
        "remote_br" => LocationScope::RemoteBr,
        "marilia_region" => LocationScope::MariliaRegion,
        _ => LocationScope::Other,
    }
}

pub fn mode_to_str(m: WorkMode) -> &'static str {
    match m {
        WorkMode::Remote => "remote",
        WorkMode::Hybrid => "hybrid",
        WorkMode::Onsite => "onsite",
        WorkMode::Unknown => "unknown",
    }
}

pub fn str_to_mode(s: &str) -> WorkMode {
    match s {
        "remote" => WorkMode::Remote,
        "hybrid" => WorkMode::Hybrid,
        "onsite" => WorkMode::Onsite,
        _ => WorkMode::Unknown,
    }
}

pub fn area_to_str(a: ItArea) -> &'static str {
    match a {
        ItArea::Dev => "dev",
        ItArea::InfraDevops => "infra_devops",
        ItArea::Support => "support",
        ItArea::DataAi => "data_ai",
        ItArea::OtherIt => "other_it",
    }
}

pub fn str_to_area(s: &str) -> ItArea {
    match s {
        "dev" => ItArea::Dev,
        "infra_devops" => ItArea::InfraDevops,
        "support" => ItArea::Support,
        "data_ai" => ItArea::DataAi,
        _ => ItArea::OtherIt,
    }
}

pub fn level_to_str(l: MatchLevel) -> &'static str {
    match l {
        MatchLevel::Alto => "ALTO",
        MatchLevel::Medio => "MEDIO",
        MatchLevel::Baixo => "BAIXO",
    }
}

pub fn str_to_level(s: &str) -> MatchLevel {
    match s {
        "ALTO" => MatchLevel::Alto,
        "MEDIO" => MatchLevel::Medio,
        _ => MatchLevel::Baixo,
    }
}

pub fn action_to_str(a: UserActionState) -> &'static str {
    match a {
        UserActionState::Inbox => "inbox",
        UserActionState::Saved => "saved",
        UserActionState::Applied => "applied",
        UserActionState::Dismissed => "dismissed",
    }
}

pub fn str_to_action(s: &str) -> UserActionState {
    match s {
        "saved" => UserActionState::Saved,
        "applied" => UserActionState::Applied,
        "dismissed" => UserActionState::Dismissed,
        _ => UserActionState::Inbox,
    }
}
