use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};

use crate::{
    bindings::{OperationKind, OperationStatus, VisibleOperation},
    calendar, sample_data as samples,
};

pub const KINDS: [&str; 6] = [
    "Operation",
    "Squadron training",
    "Wing training",
    "Roleplay",
    "Meeting",
    "Event",
];
pub const DIFFICULTIES: [&str; 4] = ["Normal", "Advanced", "Strategic", "Major"];
pub const AFFILIATIONS: [(&str, [&str; 4]); 3] = [
    (
        "Squadron",
        [
            "None selected",
            "Grim Reapers",
            "Stanton Vanguard",
            "Pathfinders",
        ],
    ),
    (
        "Wing",
        ["None selected", "Defence Wing", "Expedition Wing", ""],
    ),
    (
        "Fleet",
        ["None selected", "Horizon First Fleet", "Reserve Fleet", ""],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Arrival,
    Operations,
    Details { id: u64, live: bool },
    Creator,
    Draft,
}

impl Route {
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn parse(hash: &str) -> Self {
        match hash {
            "#operations" => Self::Operations,
            "#operations/create" => Self::Creator,
            "#operations/preview" => Self::Draft,
            other => {
                if let Some(id) = other
                    .strip_prefix("#operations/live/")
                    .and_then(|id| id.parse().ok())
                {
                    Self::Details { id, live: true }
                } else if let Some(id) = other
                    .strip_prefix("#operations/")
                    .and_then(|id| id.parse().ok())
                {
                    Self::Details { id, live: false }
                } else if other.starts_with("#operations/") {
                    Self::Operations
                } else {
                    Self::Arrival
                }
            }
        }
    }

    pub fn hash(self) -> String {
        match self {
            Self::Arrival => "#arrival".into(),
            Self::Operations => "#operations".into(),
            Self::Creator => "#operations/create".into(),
            Self::Draft => "#operations/preview".into(),
            Self::Details { id, live: true } => format!("#operations/live/{id}"),
            Self::Details { id, live: false } => format!("#operations/{id}"),
        }
    }
}

#[derive(Clone, Default)]
pub struct Signup {
    pub preferences: BTreeSet<u64>,
    pub ship: Option<usize>,
}

#[derive(Clone)]
pub struct Role {
    pub id: u64,
    pub name: String,
}

#[derive(Clone)]
pub struct Operation {
    pub id: u64,
    pub title: String,
    pub kind: &'static str,
    pub branch: &'static str,
    pub starts: NaiveDateTime,
    pub leader: String,
    pub others: u64,
    pub capacity: Option<u64>,
    pub signup: Option<Signup>,
    pub allow_ships: bool,
    pub closed: bool,
    pub live: bool,
    pub roles: Vec<Role>,
    pub location: String,
    pub voice: String,
    pub version: String,
    pub difficulty: String,
    pub cutoff: String,
    pub description: String,
    pub attention: String,
    pub affiliations: [Option<&'static str>; 3],
    pub calendar_uid: String,
}

impl Operation {
    pub fn route(&self) -> Route {
        Route::Details {
            id: self.id,
            live: self.live,
        }
    }

    pub fn count(&self) -> u64 {
        self.others.saturating_add(u64::from(self.signup.is_some()))
    }

    pub fn can_join(&self) -> bool {
        !self.closed
            && self.signup.is_none()
            && self.capacity.is_none_or(|limit| self.count() < limit)
    }

    pub fn matches(&self, joined_only: bool, branch: Option<usize>, query: &str) -> bool {
        (!joined_only || self.signup.is_some())
            && branch.is_none_or(|index| self.branch == samples::BRANCHES[index])
            && self.title.to_lowercase().contains(query)
    }

    pub fn member_preferences(&self, signup: &Signup) -> String {
        self.roles
            .iter()
            .filter(|r| signup.preferences.contains(&r.id))
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn from_live(row: VisibleOperation) -> Option<Self> {
        let starts = DateTime::from_timestamp_micros(row.starts_at.to_micros_since_unix_epoch())?;
        let rsvp = row
            .rsvp_deadline
            .and_then(|date| DateTime::from_timestamp_micros(date.to_micros_since_unix_epoch()));
        let now = now();
        let signup = row
            .my_signup
            .filter(|signup| signup.signed_off_at.is_none())
            .map(|signup| Signup {
                preferences: signup.preferred_role_ids.into_iter().collect(),
                ship: None,
            });
        Some(Self {
            id: row.id,
            calendar_uid: format!("live-{}", row.id),
            title: row.title,
            kind: KINDS[match row.kind {
                OperationKind::Operation => 0,
                OperationKind::SquadronTraining => 1,
                OperationKind::WingTraining => 2,
                OperationKind::Roleplay => 3,
                OperationKind::Meeting => 4,
                OperationKind::Event => 5,
            }],
            branch: match row.branch.as_deref() {
                Some("defence") => samples::BRANCHES[0],
                Some("industries") => samples::BRANCHES[1],
                Some("frontiers") => samples::BRANCHES[2],
                Some("lifelines") => samples::BRANCHES[3],
                _ => "",
            },
            starts: starts.naive_utc(),
            leader: format!("Member #{}", row.creator_user_id),
            others: row
                .active_signup_count
                .saturating_sub(u64::from(signup.is_some())),
            capacity: row.max_players.map(u64::from),
            signup,
            allow_ships: false,
            closed: row.status != OperationStatus::Published
                || !row.in_signup_audience
                || now >= starts
                || rsvp.is_some_and(|date| now >= date),
            live: true,
            roles: row
                .roles
                .into_iter()
                .map(|r| Role {
                    id: r.id,
                    name: r.display_name.unwrap_or(r.name),
                })
                .collect(),
            location: row.start_location.unwrap_or_default(),
            voice: String::new(),
            version: String::new(),
            difficulty: row.difficulty.unwrap_or_default(),
            cutoff: rsvp.map_or_else(
                || "At start".into(),
                |when| when.format("%Y-%m-%d · %H:%M UTC").to_string(),
            ),
            description: row.description.unwrap_or_default(),
            attention: row.extended_description.unwrap_or_default(),
            affiliations: [None; 3],
        })
    }

    pub fn calendar(&self) -> String {
        calendar::event(
            &self.calendar_uid,
            &now().format("%Y%m%dT%H%M%SZ").to_string(),
            &self.starts.format("%Y%m%dT%H%M%SZ").to_string(),
            &self.title,
            &self.location,
            &self.description,
        )
    }
}

pub(super) fn now() -> DateTime<Utc> {
    let time = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .unwrap_or_default();
    DateTime::from_timestamp_micros(time.as_micros().try_into().unwrap_or_default())
        .unwrap_or(DateTime::UNIX_EPOCH)
}

pub fn samples() -> Vec<Operation> {
    samples::TITLES
        .iter()
        .enumerate()
        .map(|(index, &title)| {
            let id = index as u64 + 1;
            Operation {
                id,
                title: title.into(),
                kind: KINDS[usize::from(index == 0)],
                branch: samples::BRANCHES[index],
                starts: NaiveDate::from_ymd_opt(2026, 6, 21 + index as u32)
                    .unwrap()
                    .and_hms_opt(18, 0, 0)
                    .unwrap(),
                leader: samples::LEADER.into(),
                others: 3,
                capacity: Some(12),
                signup: matches!(id, 2 | 3).then(Signup::default),
                allow_ships: id == 1,
                closed: id == 4,
                live: false,
                roles: roles(samples::ROLES.map(String::from)),
                location: samples::LOCATION.into(),
                voice: samples::VOICE.into(),
                version: samples::VERSION.into(),
                difficulty: "Major".into(),
                cutoff: "30 minutes before start".into(),
                description: samples::DESCRIPTION.into(),
                attention: samples::ATTENTION.into(),
                affiliations: [(id == 1).then_some("Grim Reapers"), None, None],
                calendar_uid: format!("sample-{id}"),
            }
        })
        .collect()
}

fn roles(names: impl IntoIterator<Item = String>) -> Vec<Role> {
    names
        .into_iter()
        .enumerate()
        .map(|(index, name)| Role {
            id: index as u64,
            name,
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Search,
    Title,
    Location,
    Voice,
    Version,
    Capacity,
    Cutoff,
    Role,
    Description,
    Attention,
    Server,
    Database,
    Token,
    Share,
}

impl Field {
    pub const CREATOR: [Self; 9] = [
        Self::Title,
        Self::Location,
        Self::Voice,
        Self::Version,
        Self::Capacity,
        Self::Cutoff,
        Self::Role,
        Self::Description,
        Self::Attention,
    ];

    pub fn all() -> impl Iterator<Item = Self> {
        Self::CREATOR.into_iter().chain([
            Self::Search,
            Self::Server,
            Self::Database,
            Self::Token,
            Self::Share,
        ])
    }

    pub fn setup(self) -> (&'static str, &'static str, &'static str, usize) {
        match self {
            Self::Search => ("Search operations", "Search operations…", "", 160),
            Self::Title => ("Operation title", samples::TITLES[0], "", 160),
            Self::Location => ("Starting location", "New Babbage", "", 120),
            Self::Voice => ("Voice lobby", "Operation lobby #1", "", 120),
            Self::Version => ("Game version", "LIVE 5.0", "", 32),
            Self::Capacity => ("Maximum players", "", "50", 3),
            Self::Cutoff => ("Signups close (minutes before start)", "", "30", 5),
            Self::Role => ("Roles", "e.g. Engineer", "", 255),
            Self::Description => (
                "Description",
                "Explain the operation and what the crew should bring.",
                "",
                2000,
            ),
            Self::Attention => (
                "Important information",
                "Add any special instructions.",
                "",
                1000,
            ),
            Self::Server => ("Server origin", "http://127.0.0.1:3000", "", 300),
            Self::Database => ("Database", "Database name", "", 255),
            Self::Token => ("Access token", "Short-lived Horizon member token", "", 8192),
            Self::Share => ("Operation link", "", "", 2048),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Select {
    Filter,
    Branch,
    Kind,
    Difficulty,
    Affiliation(usize),
}

impl Select {
    pub fn label(self) -> &'static str {
        match self {
            Self::Filter => "Filter by branch",
            Self::Branch => "Branch",
            Self::Kind => "Operation type",
            Self::Difficulty => "Difficulty",
            Self::Affiliation(index) => AFFILIATIONS[index].0,
        }
    }

    pub fn options(self) -> &'static [&'static str] {
        match self {
            Self::Filter => &[
                "All branches",
                "Defence",
                "Industries",
                "Frontiers",
                "Lifeline",
            ],
            Self::Branch => &samples::BRANCHES,
            Self::Kind => &KINDS,
            Self::Difficulty => &DIFFICULTIES,
            Self::Affiliation(index) => &AFFILIATIONS[index].1,
        }
    }
}

#[derive(Default)]
pub struct Draft {
    pub date: Option<NaiveDate>,
    pub time: Option<NaiveTime>,
    pub roles: Vec<String>,
    pub allow_ships: bool,
    pub branch: usize,
    pub kind: usize,
    pub difficulty: usize,
    pub affiliations: [usize; 3],
}

impl Draft {
    pub fn add_role(&mut self, name: &str) -> Result<(), &'static str> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Enter a role name.");
        }
        if self
            .roles
            .iter()
            .any(|role| role.to_lowercase() == name.to_lowercase())
        {
            return Err("That role is already listed.");
        }
        if self.roles.len() >= 50 {
            return Err("A preview operation can have up to 50 roles.");
        }
        self.roles.push(name.into());
        Ok(())
    }

    pub fn operation<'a>(
        &self,
        id: u64,
        get: impl Fn(Field) -> &'a str,
    ) -> Result<Operation, &'static str> {
        let field = |f| get(f).trim();
        let title = field(Field::Title);
        if title.is_empty() {
            return Err("Enter an operation title.");
        }
        let starts = self
            .date
            .ok_or("Select an operation date.")?
            .and_time(self.time.ok_or("Select a start time (UTC).")?);
        let capacity = field(Field::Capacity)
            .parse()
            .ok()
            .filter(|n| (1..=500).contains(n))
            .ok_or("Maximum players must be between 1 and 500.")?;
        let cutoff = field(Field::Cutoff)
            .parse::<u32>()
            .ok()
            .filter(|n| *n <= 10080)
            .ok_or("Signup cutoff must be between 0 and 10080 minutes.")?;
        Ok(Operation {
            id,
            title: title.into(),
            starts,
            branch: samples::BRANCHES[self.branch],
            kind: KINDS[self.kind],
            leader: "Preview_Pilot".into(),
            others: 0,
            capacity: Some(capacity),
            signup: None,
            allow_ships: self.allow_ships,
            closed: false,
            live: false,
            roles: roles(self.roles.iter().cloned()),
            location: field(Field::Location).into(),
            voice: field(Field::Voice).into(),
            version: field(Field::Version).into(),
            difficulty: DIFFICULTIES[self.difficulty].into(),
            cutoff: format!("{cutoff} minutes before start"),
            description: field(Field::Description).into(),
            attention: field(Field::Attention).into(),
            affiliations: std::array::from_fn(|i| {
                (self.affiliations[i] > 0).then_some(AFFILIATIONS[i].1[self.affiliations[i]])
            }),
            calendar_uid: format!("preview-{id}-{}", now().timestamp_millis()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_distinguish_live_and_sample_ids() {
        for route in [
            Route::Arrival,
            Route::Operations,
            Route::Creator,
            Route::Draft,
            Route::Details { id: 2, live: false },
            Route::Details { id: 2, live: true },
        ] {
            assert_eq!(Route::parse(&route.hash()), route);
        }
    }

    #[test]
    fn a_sample_signup_consumes_one_seat_regardless_of_preferences() {
        let mut op = samples().remove(0);
        op.signup = Some(Signup {
            preferences: [0, 1, 2].into(),
            ship: Some(1),
        });
        assert_eq!(op.count(), 4);
        assert_eq!(
            op.member_preferences(op.signup.as_ref().unwrap()),
            "Marines, Navy, Miner"
        );
        assert!(op.matches(true, Some(0), "idris"));
        assert!(!op.matches(true, Some(1), ""));
        op.signup = None;
        assert_eq!(op.count(), 3);
        assert!(!op.matches(true, None, ""));
    }

    #[test]
    fn draft_validates_utc_schedule_limits_and_roles() {
        fn operation(draft: &Draft, seats: &str) -> Result<Operation, &'static str> {
            draft.operation(5, |field| match field {
                Field::Title => " New operation ",
                Field::Capacity => seats,
                Field::Cutoff => "30",
                _ => "",
            })
        }

        let mut draft = Draft::default();
        assert!(draft.add_role(" Engineer ").is_ok());
        assert!(draft.add_role("engineer").is_err());
        assert_eq!(
            operation(&draft, "50").err(),
            Some("Select an operation date.")
        );
        draft.date = NaiveDate::from_ymd_opt(2028, 2, 29);
        assert_eq!(
            operation(&draft, "50").err(),
            Some("Select a start time (UTC).")
        );
        draft.time = NaiveTime::from_hms_opt(9, 15, 0);
        assert!(operation(&draft, "501").is_err());
        let op = operation(&draft, "50").unwrap();
        assert_eq!(op.title, "New operation");
        assert_eq!(op.roles[0].name, "Engineer");
        assert!(op.calendar().contains("DTSTART:20280229T091500Z"));
    }
}
