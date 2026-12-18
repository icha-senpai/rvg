//! Operations views shared by the sample preview and the live subscription.
use std::{cell::RefCell, rc::Rc};

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    Document, Element, Event, FormData, HtmlDialogElement, HtmlElement, HtmlFormElement,
    HtmlInputElement, HtmlSelectElement, KeyboardEvent, SubmitEvent, Window,
};

use super::live_operations::{
    Config, Live, OperationKind, OperationStatus, Phase, VisibleOperation,
};
use super::{calendar, focus_without_scroll, listen, sample_data};

const SAMPLE_OPERATION_COUNT: u64 = sample_data::TITLES.len() as u64;
const AFFILIATIONS: [(&str, &str); 3] = [
    ("squadron", "Squadron"),
    ("wing", "Wing"),
    ("fleet", "Fleet"),
];
const SAMPLE_HANGAR: [&str; 3] = sample_data::HANGAR;

#[derive(Default)]
struct Signup {
    preferences: Vec<String>,
    ship: Option<String>,
}

struct Role {
    id: u64,
    name: String,
}

impl Role {
    fn samples(names: impl IntoIterator<Item = String>) -> Vec<Self> {
        names
            .into_iter()
            .enumerate()
            .map(|(id, name)| Self {
                id: id as u64,
                name,
            })
            .collect()
    }
}

struct Operation {
    id: u64,
    title: String,
    kind: String,
    branch: String,
    date: String,
    time: String,
    leader: String,
    participants: usize,
    capacity: Option<usize>,
    signup: Option<Signup>,
    allow_ships: bool,
    closed: bool,
    live: bool,
    roles: Vec<Role>,
    location: String,
    voice: String,
    version: String,
    difficulty: String,
    cutoff: String,
    description: String,
    attention: String,
    affiliations: [String; 3],
    calendar_uid: String,
}

impl Operation {
    fn sample(id: u64) -> Self {
        let index = id as usize - 1;
        Self {
            id,
            title: sample_data::TITLES[index].into(),
            kind: if id == 1 {
                "Squadron training"
            } else {
                "Operation"
            }
            .into(),
            branch: sample_data::BRANCHES[index].into(),
            date: format!("2026-06-{}", 20 + id),
            time: "18:00".into(),
            leader: sample_data::LEADER.into(),
            participants: 3,
            capacity: Some(12),
            signup: matches!(id, 2 | 3).then(Signup::default),
            allow_ships: id == 1,
            closed: id == 4,
            live: false,
            roles: Role::samples(sample_data::ROLES.map(String::from)),
            location: sample_data::LOCATION.into(),
            voice: sample_data::VOICE.into(),
            version: sample_data::VERSION.into(),
            difficulty: "Major".into(),
            cutoff: "30".into(),
            description: sample_data::DESCRIPTION.into(),
            attention: sample_data::ATTENTION.into(),
            affiliations: [
                if id == 1 {
                    "Grim Reapers".into()
                } else {
                    String::new()
                },
                String::new(),
                String::new(),
            ],
            calendar_uid: format!("sample-{id}"),
        }
    }

    fn from_form(data: &FormData, id: u64, roles: Vec<String>) -> Self {
        let get = |key| {
            data.get(key)
                .as_string()
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        Self {
            id,
            title: get("title"),
            kind: get("kind"),
            branch: get("branch"),
            date: get("date"),
            time: get("time"),
            leader: "Preview_Pilot".into(),
            participants: 0,
            capacity: Some(get("capacity").parse().unwrap_or(1)),
            signup: None,
            allow_ships: data.has("allow-ships"),
            closed: false,
            live: false,
            roles: Role::samples(roles),
            location: get("location"),
            voice: get("voice"),
            version: get("version"),
            difficulty: get("difficulty"),
            cutoff: get("cutoff"),
            description: get("description"),
            attention: get("attention"),
            affiliations: AFFILIATIONS.map(|(name, _)| get(name)),
            calendar_uid: format!("preview-{id}-{}", js_sys::Date::now() as u64),
        }
    }

    fn from_live(row: VisibleOperation) -> Option<Self> {
        if !matches!(
            row.status,
            OperationStatus::Published | OperationStatus::InProgress
        ) {
            return None;
        }
        let starts = row.starts_at.to_micros_since_unix_epoch() as f64 / 1000.0;
        let now = js_sys::Date::now();
        let rsvp = row
            .rsvp_deadline
            .map(|value| value.to_micros_since_unix_epoch() as f64 / 1000.0);
        let (date, time) = utc(starts);
        let roles: Vec<_> = row
            .roles
            .into_iter()
            .map(|role| Role {
                id: role.id,
                name: role.display_name.unwrap_or(role.name),
            })
            .collect();
        let signup = row
            .my_signup
            .filter(|signup| signup.signed_off_at.is_none())
            .map(|signup| Signup {
                preferences: roles
                    .iter()
                    .filter(|role| signup.preferred_role_ids.contains(&role.id))
                    .map(|role| role.name.clone())
                    .collect(),
                ship: None,
            });
        let count = usize::try_from(row.active_signup_count).unwrap_or(usize::MAX);
        Some(Self {
            id: row.id,
            title: row.title,
            kind: match row.kind {
                OperationKind::Operation => "Operation",
                OperationKind::SquadronTraining => "Squadron training",
                OperationKind::WingTraining => "Wing training",
                OperationKind::Roleplay => "Roleplay",
                OperationKind::Meeting => "Meeting",
                OperationKind::Event => "Event",
            }
            .into(),
            branch: match row.branch.as_deref() {
                Some("defence") => "Defence",
                Some("industries") => "Industries",
                Some("frontiers") => "Frontiers",
                Some("lifelines") => "Lifeline",
                _ => "",
            }
            .into(),
            date,
            time,
            leader: format!("Member #{}", row.creator_user_id),
            participants: count.saturating_sub(usize::from(signup.is_some())),
            capacity: row.max_players.map(|limit| limit as usize),
            signup,
            allow_ships: false,
            closed: row.status != OperationStatus::Published
                || !row.in_signup_audience
                || now >= starts
                || rsvp.is_some_and(|deadline| now >= deadline),
            live: true,
            roles,
            location: row.start_location.unwrap_or_default(),
            voice: String::new(),
            version: String::new(),
            difficulty: row.difficulty.unwrap_or_default(),
            cutoff: rsvp.map_or_else(
                || "At start".into(),
                |deadline| {
                    let (date, time) = utc(deadline);
                    format!("{date} · {time} UTC")
                },
            ),
            description: row.description.unwrap_or_default(),
            attention: row.extended_description.unwrap_or_default(),
            affiliations: Default::default(),
            calendar_uid: format!("live-{}", row.id),
        })
    }

    fn count(&self) -> usize {
        self.participants + usize::from(self.signup.is_some())
    }

    fn can_join(&self) -> bool {
        !self.closed && self.capacity.is_none_or(|limit| self.count() < limit)
    }

    fn date_parts(&self) -> (&str, &str, &str) {
        let mut parts = self.date.split('-');
        let year = parts.next().unwrap_or_default();
        let month = parts
            .next()
            .and_then(|value| value.parse::<usize>().ok())
            .and_then(|value| value.checked_sub(1))
            .and_then(|index| MONTHS.get(index))
            .copied()
            .unwrap_or_default();
        (parts.next().unwrap_or_default(), month, year)
    }

    fn calendar_href(&self) -> String {
        let iso = String::from(js_sys::Date::new_0().to_iso_string());
        let stamp = iso
            .split('.')
            .next()
            .unwrap_or_default()
            .replace(['-', ':'], "")
            + "Z";
        let starts_at = format!(
            "{}T{}00Z",
            self.date.replace('-', ""),
            self.time.replace(':', "")
        );
        let text = calendar::event(
            &self.calendar_uid,
            &stamp,
            &starts_at,
            &self.title,
            &self.location,
            &self.description,
        );
        format!(
            "data:text/calendar;charset=utf-8,{}",
            String::from(js_sys::encode_uri_component(&text))
        )
    }
}

fn utc(ms: f64) -> (String, String) {
    let date = js_sys::Date::new(&JsValue::from_f64(ms));
    (
        format!(
            "{:04}-{:02}-{:02}",
            date.get_utc_full_year(),
            date.get_utc_month() + 1,
            date.get_utc_date()
        ),
        format!("{:02}:{:02}", date.get_utc_hours(), date.get_utc_minutes()),
    )
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn display(value: &str) -> String {
    if value.is_empty() {
        "Not specified".into()
    } else {
        escape(value)
    }
}

fn date_badge(op: &Operation) -> String {
    let (day, month, _) = op.date_parts();
    format!(
        r#"<time class="op-date" datetime="{}"><span>{month}</span><strong>{}</strong></time>"#,
        escape(&op.date),
        escape(day)
    )
}

fn signup_action(op: &Operation, pending: bool) -> String {
    if pending {
        return "<span class=\"op-closed\">Updating signup…</span>".into();
    }
    let (label, class, action) = if op.signup.is_some() {
        ("Sign off", "op-danger", "leave")
    } else if op.can_join() {
        ("Sign up", "op-success", "join")
    } else {
        return "<span class=\"op-closed\">Signups closed</span>".into();
    };
    format!(
        r#"<button type="button" class="op-action {class}" data-op-action="{action}" data-op-id="{}">{label}</button>"#,
        op.id
    )
}

fn icon(name: &str) -> String {
    // All callers pass checked-in icon names.
    format!(
        r##"<svg class="op-icon" viewBox="0 0 24 24" aria-hidden="true"><use href="./art/operation-icons.svg#{name}"></use></svg>"##
    )
}

fn detail_fact(name: &str, title: &str, value: &str) -> String {
    format!(
        r#"<div><dt>{}{title}</dt><dd>{value}</dd></div>"#,
        icon(name)
    )
}

fn card(op: &Operation, pending: bool) -> String {
    let route = if op.live {
        "operations/live"
    } else {
        "operations"
    };
    let joined = if op.signup.is_some() {
        " op-joined"
    } else {
        ""
    };
    format!(
        r##"<article class="op-card{joined}"><div class="op-card-body">
      {}
      <div class="op-insignia"><img src="./art/squadrons.webp" alt=""></div>
      <div class="op-card-info">
        <span class="op-kicker">{}</span>
        <h2>{}</h2>
        <div class="op-meta"><span>{} {}</span><span>{} {} joined</span>
          <span class="op-host"><img src="./art/avatar.webp" alt=""> Hosted by <b>{}</b></span></div>
      </div>
      <div class="op-card-actions">{}
        <a class="op-action op-view" href="#{route}/{}">View operation {}</a></div>
    </div></article>"##,
        date_badge(op),
        escape(&op.kind),
        escape(&op.title),
        icon("clock"),
        escape(&op.time),
        icon("crew"),
        op.count(),
        escape(&op.leader),
        signup_action(op, pending),
        op.id,
        icon("chevron-down")
    )
}

fn detail(op: &Operation, preview: bool, pending: bool, mode: &str) -> String {
    let (day, month, year) = op.date_parts();
    let back = if preview {
        "#operations/create"
    } else {
        "#operations"
    };
    let action = if preview {
        String::new()
    } else {
        signup_action(op, pending)
    };
    let roles = display(
        &op.roles
            .iter()
            .map(|role| role.name.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    );
    let [squadron, wing, fleet] = &op.affiliations;
    let affiliation = if squadron.is_empty() {
        escape(&op.branch)
    } else {
        format!(
            "{} for: <strong>{}</strong>",
            escape(&op.kind),
            escape(squadron)
        )
    };
    let affiliation = [wing, fleet]
        .into_iter()
        .filter(|name| !name.is_empty())
        .fold(affiliation, |text, name| {
            format!("{text} · {}", escape(name))
        });
    let mut people = Vec::new();
    if let Some(signup) = &op.signup {
        let label = if signup.preferences.is_empty() {
            "No role preference".into()
        } else {
            format!("Prefers: {}", escape(&signup.preferences.join(", ")))
        };
        let ship = signup.ship.as_ref().map_or_else(String::new, |name| {
            format!("<small>Ship: {}</small>", escape(name))
        });
        let pilot = if op.live { "You" } else { "Preview_Pilot" };
        people.push(format!(r#"<li><img src="./art/avatar.webp" alt=""><span>{pilot} <small>{label}</small>{ship}</span></li>"#));
    }
    if op.live {
        if op.participants > 0 {
            people.push(format!("<li>{} other signups</li>", op.participants));
        }
    } else {
        for name in ["Pheried", "Vega", "Rook"]
            .into_iter()
            .take(op.participants)
        {
            people.push(format!(
                r#"<li><img src="./art/operation-leader.jpg" alt=""><span>{name}</span>{}</li>"#,
                if name == op.leader {
                    icon("leader")
                } else {
                    String::new()
                }
            ));
        }
    }
    if people.is_empty() {
        people.push("<li>No signups yet.</li>".into());
    }
    let when = format!(
        "{} {month} {} · {} UTC",
        escape(day),
        escape(year),
        escape(&op.time)
    );
    let kind = format!("{} · {}", escape(&op.kind), display(&op.difficulty));
    let cutoff = if op.live {
        escape(&op.cutoff)
    } else {
        format!("{} minutes before start", escape(&op.cutoff))
    };
    let location_label = format!("Location <small>{}</small>", escape(&op.version));
    let facts = [
        detail_fact("calendar", "When", &when),
        detail_fact("shield", "Operation type", &kind),
        detail_fact("pin", &location_label, &display(&op.location)),
        detail_fact("headset", "Voice channel", &display(&op.voice)),
        detail_fact("crew", "Roles", &roles),
        detail_fact("clock", "Signups close", &cutoff),
    ]
    .join("");
    let leader_image = if op.leader == "Pheried" {
        "operation-leader.jpg"
    } else {
        "avatar.webp"
    };
    let link = if !preview && (op.live || op.id <= SAMPLE_OPERATION_COUNT) {
        format!(
            r#"<button type="button" class="op-action" data-copy-operation>{} Copy link</button>"#,
            icon("link")
        )
    } else {
        format!(
            r#"<button type="button" class="op-action" disabled title="This operation exists only in your tab">{} Copy link</button>"#,
            icon("link")
        )
    };
    let download = if preview {
        format!(
            r#"<button type="button" class="op-action" disabled title="Publish in the preview first">{} Add to calendar</button>"#,
            icon("calendar")
        )
    } else {
        format!(
            r#"<a class="op-action" href="{}" download="horizon-operation-{}.ics">{} Add to calendar</a>"#,
            op.calendar_href(),
            op.id,
            icon("calendar")
        )
    };
    let (count, bar) = op.capacity.map_or_else(
        || (op.count().to_string(), String::new()),
        |capacity| {
            let percent = op.count().saturating_mul(100).checked_div(capacity).unwrap_or(0).min(100);
            (
                format!("{} / {capacity}", op.count()),
                format!(r#"<div class="op-fill"><progress value="{}" max="{capacity}" aria-label="Signup capacity"></progress><span>{percent}%</span></div>"#, op.count()),
            )
        },
    );
    let leader_rank = if op.live { "Host" } else { "Director" };
    format!(
        r##"<div class="ops-page-actions">
          <a class="ops-back" href="{back}">← {}</a>{mode}</div>
        <div class="op-detail-sheet">
        <div class="op-detail-header">{}
          <img class="op-detail-insignia" src="./art/squadrons.webp" alt="">
          <div class="op-detail-title"><h1 tabindex="-1">{}</h1><p>{affiliation}</p></div>
          <div class="op-detail-actions">{action}<a class="op-action op-collapse" href="{back}" aria-label="Collapse operation">{}</a></div>
        </div>
        <div class="op-detail-grid">
          <aside class="op-leader"><h2>Operation leader</h2>
            <img class="op-leader-photo" src="./art/{leader_image}" alt=""><strong>{}</strong><small>{leader_rank}</small>
            <div class="op-leader-tools">{link}{download}<small class="op-link-status" data-link-status role="status"></small></div>
            <div class="op-leader-tools"><h3>Operation controls</h3>
              <button type="button" class="op-action op-success" disabled title="Not available in this preview">{} Run operation</button>
              <button type="button" class="op-action" disabled title="Not available in this preview">{} Edit operation</button>
            </div>
          </aside>
          <div class="op-briefing">
            <div class="op-facts"><h2>Operation details</h2><dl>{facts}</dl></div>
            <div class="op-copy">
              <section><h3>Description</h3><p>{}</p></section>
              <section><h3>Attention</h3><p>{}</p></section>
            </div>
          </div>
          <aside class="op-participants">
            <div class="op-participant-summary"><h2>Participants <small>{count} joined</small></h2>{bar}</div>
            <ul>{}</ul>
          </aside>
        </div></div>"##,
        if preview {
            "Back to creator"
        } else {
            "Operations"
        },
        date_badge(op),
        escape(&op.title),
        icon("chevron-up"),
        escape(&op.leader),
        icon("play"),
        icon("edit"),
        display(&op.description),
        display(&op.attention),
        people.join("")
    )
}

enum Route {
    Arrival,
    Overview,
    Details(u64, bool),
    Creator,
    Preview,
}

struct State {
    items: Vec<Operation>,
    joined_only: bool,
    draft_roles: Vec<String>,
    draft: Option<Operation>,
    dialog_op: Option<u64>,
}

impl State {
    fn route(&self, hash: &str, live: bool) -> Route {
        match hash {
            "#operations" => Route::Overview,
            "#operations/create" if !live => Route::Creator,
            "#operations/preview" if !live && self.draft.is_some() => Route::Preview,
            other => {
                if let Some(id) = other
                    .strip_prefix("#operations/live/")
                    .and_then(|id| id.parse().ok())
                {
                    return Route::Details(id, true);
                }
                if let Some(id) = other.strip_prefix("#operations/") {
                    if !live
                        && let Ok(id) = id.parse::<u64>()
                        && self.items.iter().any(|op| op.id == id)
                    {
                        return Route::Details(id, false);
                    }
                    return Route::Overview;
                }
                Route::Arrival
            }
        }
    }
}

struct Portal {
    window: Window,
    root: Element,
    main: HtmlElement,
    title: Element,
    nav_arrival: Element,
    nav_operations: Element,
    overview: Element,
    overview_mode: Element,
    create_link: Element,
    list: Element,
    details: Element,
    creator: Element,
    search: HtmlInputElement,
    branch: HtmlSelectElement,
    create: HtmlFormElement,
    signup: HtmlFormElement,
    dialog: HtmlDialogElement,
    signup_roles: Element,
    signup_ships: Element,
    share_dialog: HtmlDialogElement,
    share_url: HtmlInputElement,
    connection_dialog: HtmlDialogElement,
    connection_form: HtmlFormElement,
    connection_error: Element,
    connection_token: HtmlInputElement,
    affiliation_fields: [HtmlSelectElement; 3],
    affiliation_chips: Element,
    new_role: HtmlInputElement,
    role_chips: Element,
    role_feedback: Element,
    status: Element,
    state: RefCell<State>,
    live: Rc<Live>,
}

impl Portal {
    fn render_affiliations(&self) {
        let chips: String = self.affiliation_fields.iter().enumerate().filter_map(|(index, field)| {
            let value = field.value();
            if value.is_empty() { return None; }
            let label = escape(&value);
            let (_, kind) = AFFILIATIONS[index];
            Some(format!(r#"<li>{label}<button type="button" data-remove-affiliation="{index}" aria-label="Remove {kind} affiliation">×</button></li>"#))
        }).collect();
        self.affiliation_chips.set_inner_html(&chips);
    }

    fn copy_operation(&self) {
        let Ok(url) = self.window.location().href() else {
            return;
        };
        let window = self.window.clone();
        let dialog = self.share_dialog.clone();
        let input = self.share_url.clone();
        let status = self
            .details
            .query_selector("[data-link-status]")
            .ok()
            .flatten();
        let navigator = window.navigator();
        let clipboard = js_sys::Reflect::get(navigator.as_ref(), &JsValue::from_str("clipboard"))
            .ok()
            .and_then(|value| value.dyn_into::<web_sys::Clipboard>().ok());
        // Start the write in the click handler, while the user gesture is active.
        let write = clipboard.map(|clipboard| clipboard.write_text(&url));
        spawn_local(async move {
            let copied = match write {
                Some(promise) => JsFuture::from(promise).await.is_ok(),
                None => false,
            };
            if window.location().href().ok().as_deref() != Some(url.as_str()) {
                return;
            }
            if copied {
                if let Some(status) = status {
                    status.set_text_content(Some("Link copied."));
                }
            } else {
                input.set_value(&url);
                if dialog.show_modal().is_ok() {
                    input.select();
                }
            }
        });
    }

    fn render_draft_roles(&self) {
        let chips: String = self.state.borrow().draft_roles.iter().enumerate()
            .map(|(index, role)| {
                let label = escape(role);
                format!(r#"<li>{label}<button type="button" data-remove-role="{index}" aria-label="Remove {label}">×</button></li>"#)
            }).collect();
        self.role_chips.set_inner_html(&chips);
    }

    fn add_draft_role(&self, require_value: bool) -> bool {
        let value = self.new_role.value();
        let role = value.trim();
        let mut state = self.state.borrow_mut();
        let message = if role.is_empty() {
            if !require_value {
                return true;
            }
            "Enter a role name first."
        } else if state
            .draft_roles
            .iter()
            .any(|other| other.to_lowercase() == role.to_lowercase())
        {
            "That role has already been added."
        } else {
            state.draft_roles.push(role.into());
            drop(state);
            self.new_role.set_value("");
            self.render_draft_roles();
            self.role_feedback.set_text_content(None);
            return true;
        };
        self.role_feedback.set_text_content(Some(message));
        let _ = self.new_role.focus();
        false
    }

    fn show(&self) -> Route {
        self.state.borrow().route(
            &self.window.location().hash().unwrap_or_default(),
            self.live.phase() != Phase::Sample,
        )
    }

    fn mode(&self) -> String {
        let phase = self.live.phase();
        let label = phase.label();
        let button = if phase == Phase::Sample {
            "Connect live"
        } else {
            "Connection settings"
        };
        let notice = escape(&self.live.notice());
        let notice = if notice.is_empty() {
            String::new()
        } else {
            format!("<p>{notice}</p>")
        };
        format!(
            r#"<div class="ops-mode ops-preview-note"><span>{label}</span><button type="button" class="op-action" data-open-connection>{button}</button>{notice}</div>"#
        )
    }

    fn submit_connection(self: &Rc<Self>, event: Event) {
        if submitter(&event).is_some_and(|button| button.has_attribute("formmethod")) {
            return;
        }
        event.prevent_default();
        let Ok(data) = FormData::new_with_form(&self.connection_form) else {
            return;
        };
        let get = |name| data.get(name).as_string().unwrap_or_default();
        match Config::new(get("server"), get("database"), get("token")) {
            Ok(config) => {
                self.connection_token.set_value("");
                self.connection_dialog.close();
                let weak = Rc::downgrade(self);
                self.live.connect(config, move || {
                    if let Some(portal) = weak.upgrade() {
                        if portal.live.phase() != Phase::Ready && portal.dialog.open() {
                            portal.dialog.close();
                        }
                        portal.render();
                    }
                });
                focus_without_scroll(&self.main);
            }
            Err(error) => self.connection_error.set_text_content(Some(error)),
        }
    }

    fn live_operation(&self, id: u64) -> Option<Operation> {
        self.live
            .operations()
            .into_iter()
            .find(|row| row.id == id)
            .and_then(Operation::from_live)
    }

    fn render(&self) {
        let route = self.show();
        let is_arrival = matches!(route, Route::Arrival);
        attr(
            &self.root,
            "data-page",
            if is_arrival { "arrival" } else { "operations" },
        );
        current(&self.nav_arrival, is_arrival);
        current(&self.nav_operations, !is_arrival);
        let creator = matches!(route, Route::Creator);
        let title = match route {
            Route::Arrival => "Arrival Platform",
            Route::Creator | Route::Preview => "Operation Creator",
            _ => "Operations",
        };
        self.title.set_text_content(Some(title));
        if let Some(document) = self.window.document() {
            document.set_title(&format!("{title} · Horizon 2"));
        }
        visible(&self.overview, matches!(route, Route::Overview));
        visible(
            &self.details,
            matches!(route, Route::Details(..) | Route::Preview),
        );
        visible(&self.creator, creator);
        match route {
            Route::Overview => {
                visible(&self.create_link, self.live.phase() == Phase::Sample);
                self.overview_mode.set_inner_html(&self.mode());
                self.render_list();
            }
            Route::Details(id, false) => {
                if let Some(op) = self.state.borrow().items.iter().find(|op| op.id == id) {
                    self.details
                        .set_inner_html(&detail(op, false, false, &self.mode()));
                }
            }
            Route::Details(id, true) => {
                let mode = self.mode();
                let html = if let Some(op) = self.live_operation(id) {
                    detail(&op, false, self.live.pending(), &mode)
                } else {
                    let status = match self.live.phase() {
                        Phase::Sample => {
                            "Connect to the same database to open this live operation."
                        }
                        Phase::Ready => "This operation isn't available to this account.",
                        phase => phase.label(),
                    };
                    format!(
                        r##"<div class="ops-page-actions"><a class="ops-back" href="#operations">← Operations</a>{mode}</div><p class="op-empty">{status}</p>"##
                    )
                };
                self.details.set_inner_html(&html);
            }
            Route::Preview => {
                if let Some(op) = &self.state.borrow().draft {
                    self.details.set_inner_html(&detail(
                        op,
                        true,
                        false,
                        r#"<span class="ops-preview-note">Unpublished preview</span>"#,
                    ));
                }
            }
            _ => {}
        }
    }

    fn render_list(&self) {
        let query = self.search.value().trim().to_lowercase();
        let branch = self.branch.value();
        let state = self.state.borrow();
        for (selector, active) in [
            ("upcoming", !state.joined_only),
            ("joined", state.joined_only),
        ] {
            if let Ok(Some(button)) = self
                .overview
                .query_selector(&format!("[data-filter={selector}]"))
            {
                attr(
                    &button,
                    "aria-pressed",
                    if active { "true" } else { "false" },
                );
            }
        }
        let phase = self.live.phase();
        let filter = |op: &&Operation| {
            (!state.joined_only || op.signup.is_some())
                && (branch.is_empty() || op.branch == branch)
                && op.title.to_lowercase().contains(&query)
        };
        let list: String = if phase == Phase::Sample {
            state
                .items
                .iter()
                .rev()
                .filter(filter)
                .map(|op| card(op, false))
                .collect()
        } else if phase == Phase::Ready {
            let mut operations: Vec<_> = self
                .live
                .operations()
                .into_iter()
                .filter_map(Operation::from_live)
                .collect();
            operations.sort_by(|a, b| (&a.date, &a.time, a.id).cmp(&(&b.date, &b.time, b.id)));
            operations
                .iter()
                .filter(filter)
                .map(|op| card(op, self.live.pending()))
                .collect()
        } else {
            String::new()
        };
        if list.is_empty() {
            let message = if matches!(phase, Phase::Sample | Phase::Ready) {
                "No operations match these filters."
            } else {
                phase.label()
            };
            self.list
                .set_inner_html(&format!(r#"<p class="op-empty">{message}</p>"#));
        } else {
            self.list.set_inner_html(&list);
        }
    }

    fn click(&self, event: Event) {
        let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
        else {
            return;
        };
        if matches!(target.closest(".skip-link"), Ok(Some(_))) {
            event.prevent_default();
            let _ = self.main.focus();
        } else if matches!(target.closest("[data-copy-operation]"), Ok(Some(_))) {
            self.copy_operation();
        } else if matches!(target.closest("[data-open-connection]"), Ok(Some(_))) {
            self.connection_error.set_text_content(None);
            let _ = self.connection_dialog.show_modal();
        } else if matches!(target.closest("[data-use-samples]"), Ok(Some(_))) {
            self.connection_dialog.close();
            self.live.use_samples();
            if matches!(self.show(), Route::Details(_, true)) {
                let _ = self.window.location().set_hash("#operations");
            }
            self.render();
            focus_without_scroll(&self.main);
        } else if let Ok(Some(button)) = target.closest("[data-remove-affiliation]")
            && let Some(field) = button
                .get_attribute("data-remove-affiliation")
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| self.affiliation_fields.get(i))
        {
            field.set_value("");
            self.render_affiliations();
            focus_without_scroll(field);
        } else if matches!(target.closest("[data-add-role]"), Ok(Some(_))) {
            self.add_draft_role(true);
            focus_without_scroll(&self.new_role);
        } else if let Ok(Some(button)) = target.closest("[data-remove-role]")
            && let Some(index) = button
                .get_attribute("data-remove-role")
                .and_then(|i| i.parse::<usize>().ok())
        {
            let mut state = self.state.borrow_mut();
            if index < state.draft_roles.len() {
                state.draft_roles.remove(index);
            }
            drop(state);
            self.render_draft_roles();
            self.role_feedback.set_text_content(None);
            focus_without_scroll(&self.new_role);
        } else if let Ok(Some(button)) = target.closest("[data-filter]") {
            self.state.borrow_mut().joined_only =
                button.get_attribute("data-filter").as_deref() == Some("joined");
            self.render_list();
        } else if let Ok(Some(button)) = target.closest("[data-op-action]")
            && let Some(id) = button
                .get_attribute("data-op-id")
                .and_then(|id| id.parse::<u64>().ok())
        {
            let leave = button.get_attribute("data-op-action").as_deref() == Some("leave");
            if self.live.phase() == Phase::Ready {
                if leave {
                    self.live.change_signup(id, None);
                    self.render();
                    focus_without_scroll(&self.main);
                } else if let Some(op) = self.live_operation(id) {
                    self.open_signup(&op);
                }
            } else if self.live.phase() == Phase::Sample {
                if leave {
                    if let Some(op) = self
                        .state
                        .borrow_mut()
                        .items
                        .iter_mut()
                        .find(|op| op.id == id)
                    {
                        op.signup = None;
                    }
                    self.status
                        .set_text_content(Some("Signed off in the preview."));
                    self.render();
                    focus_without_scroll(&self.main);
                } else {
                    let state = self.state.borrow();
                    if let Some(op) = state.items.iter().find(|op| op.id == id && op.can_join()) {
                        self.render_signup_options(op);
                        drop(state);
                        self.show_signup(id);
                    }
                }
            }
        }
    }

    fn render_signup_options(&self, op: &Operation) {
        let options: String = op.roles.iter().map(|role| {
            format!(r#"<label><input type="checkbox" name="role" value="{}"><span>{}</span></label>"#, role.id, escape(&role.name))
        }).collect();
        self.signup_roles.set_inner_html(if options.is_empty() {
            "<p>No roles are listed for this operation.</p>"
        } else {
            &options
        });
        self.signup.reset();
        visible(&self.signup_ships, op.allow_ships);
    }

    fn show_signup(&self, id: u64) {
        self.state.borrow_mut().dialog_op = Some(id);
        let _ = self.dialog.show_modal();
    }

    fn open_signup(&self, op: &Operation) {
        if op.can_join() && !self.live.pending() {
            self.render_signup_options(op);
            self.show_signup(op.id);
        }
    }

    fn submit_signup(&self, event: Event) {
        if submitter(&event).is_some_and(|button| button.has_attribute("formmethod")) {
            return;
        }
        event.prevent_default();
        let Ok(data) = FormData::new_with_form(&self.signup) else {
            return;
        };
        let roles: Vec<u64> = data
            .get_all("role")
            .iter()
            .filter_map(|value| value.as_string()?.parse().ok())
            .collect();
        let id = self.state.borrow_mut().dialog_op.take();
        let mut state = self.state.borrow_mut();
        if let Some(id) = id {
            if self.live.phase() == Phase::Ready {
                self.live.change_signup(id, Some(roles));
            } else if self.live.phase() == Phase::Sample
                && let Some(op) = state
                    .items
                    .iter_mut()
                    .find(|op| op.id == id && op.can_join())
            {
                let preferences = op
                    .roles
                    .iter()
                    .filter(|role| roles.contains(&role.id))
                    .map(|role| role.name.clone())
                    .collect();
                let ship = data
                    .get("ship")
                    .as_string()
                    .filter(|name| op.allow_ships && SAMPLE_HANGAR.contains(&name.as_str()));
                op.signup = Some(Signup { preferences, ship });
                self.status
                    .set_text_content(Some("Signed up in the preview."));
            }
        }
        drop(state);
        self.dialog.close();
        self.render();
        focus_without_scroll(&self.main);
    }

    fn submit_create(&self, event: Event) {
        event.prevent_default();
        if self.live.phase() != Phase::Sample {
            return;
        }
        if !self.add_draft_role(false) {
            return;
        }
        let Ok(data) = FormData::new_with_form(&self.create) else {
            return;
        };
        let mut state = self.state.borrow_mut();
        let id = state.items.len() as u64 + 1;
        let op = Operation::from_form(&data, id, state.draft_roles.clone());
        if op.title.is_empty() {
            if let Ok(Some(title)) = self.create.query_selector("[name=title]")
                && let Ok(title) = title.dyn_into::<HtmlInputElement>()
            {
                title.set_value("");
                title.report_validity();
            }
            return;
        }
        if submitter(&event).is_some_and(|button| button.has_attribute("data-create-action")) {
            state.draft = Some(op);
            let _ = self.window.location().set_hash("#operations/preview");
        } else {
            state.items.push(op);
            state.draft_roles.clear();
            state.draft = None;
            drop(state);
            self.create.reset();
            self.render_draft_roles();
            self.render_affiliations();
            self.status
                .set_text_content(Some("Operation published in the preview only."));
            let _ = self
                .window
                .location()
                .set_hash(&format!("#operations/{id}"));
        }
    }
}

fn attr(el: &Element, name: &str, value: &str) {
    let _ = el.set_attribute(name, value);
}

fn visible(el: &Element, show: bool) {
    if show {
        let _ = el.remove_attribute("hidden");
    } else {
        attr(el, "hidden", "");
    }
}

fn current(el: &Element, selected: bool) {
    if selected {
        attr(el, "aria-current", "page");
    } else {
        let _ = el.remove_attribute("aria-current");
    }
}

fn submitter(event: &Event) -> Option<HtmlElement> {
    event.dyn_ref::<SubmitEvent>()?.submitter()?.dyn_into().ok()
}

pub(super) fn mount(window: &Window, document: &Document, root: &Element) -> Result<(), JsValue> {
    fn get<T: JsCast>(document: &Document, id: &str) -> Result<T, JsValue> {
        document
            .get_element_by_id(id)
            .ok_or_else(|| JsValue::from_str(id))?
            .dyn_into::<T>()
            .map_err(Into::into)
    }
    let portal = Rc::new(Portal {
        window: window.clone(),
        root: root.clone(),
        main: get(document, "portal-content")?,
        title: get(document, "platform-title")?,
        nav_arrival: root
            .query_selector("nav a[href='#arrival']")?
            .ok_or("Arrival link missing")?,
        nav_operations: root
            .query_selector("nav a[href='#operations']")?
            .ok_or("Operations link missing")?,
        overview: get(document, "ops-overview")?,
        overview_mode: get(document, "ops-mode")?,
        create_link: get(document, "ops-create-link")?,
        list: get(document, "ops-list")?,
        details: get(document, "ops-details")?,
        creator: get(document, "ops-creator")?,
        search: get(document, "ops-query")?,
        branch: get(document, "ops-branch")?,
        create: get(document, "op-create-form")?,
        signup: get(document, "op-signup-form")?,
        dialog: get(document, "op-signup")?,
        signup_roles: get(document, "op-signup-roles")?,
        signup_ships: get(document, "op-signup-ships")?,
        share_dialog: get(document, "op-share")?,
        share_url: get(document, "op-share-url")?,
        connection_dialog: get(document, "op-connection")?,
        connection_form: get(document, "op-connection-form")?,
        connection_error: get(document, "op-connection-error")?,
        connection_token: root
            .query_selector("#op-connection-form input[name=token]")?
            .ok_or("Connection token field missing")?
            .dyn_into()?,
        affiliation_fields: [
            get(document, "op-squadron")?,
            get(document, "op-wing")?,
            get(document, "op-fleet")?,
        ],
        affiliation_chips: get(document, "op-affiliations")?,
        new_role: get(document, "op-new-role")?,
        role_chips: get(document, "op-role-chips")?,
        role_feedback: get(document, "op-role-feedback")?,
        status: get(document, "ops-status")?,
        live: Rc::new(Live::default()),
        state: RefCell::new(State {
            items: (1..=SAMPLE_OPERATION_COUNT)
                .rev()
                .map(Operation::sample)
                .collect(),
            joined_only: false,
            draft_roles: Vec::new(),
            draft: None,
            dialog_op: None,
        }),
    });
    listen(window, "hashchange", {
        let portal = portal.clone();
        move |_| {
            portal.dialog.close();
            portal.share_dialog.close();
            portal.connection_dialog.close();
            portal.render();
            portal.window.scroll_to_with_x_and_y(0.0, 0.0);
            focus_without_scroll(&portal.main);
        }
    })?;
    listen(root, "click", {
        let portal = portal.clone();
        move |event| portal.click(event)
    })?;
    listen(&portal.new_role, "keydown", {
        let portal = portal.clone();
        move |event| {
            if event
                .dyn_ref::<KeyboardEvent>()
                .is_some_and(|key| key.key() == "Enter" && !key.is_composing())
            {
                event.prevent_default();
                portal.add_draft_role(true);
            }
        }
    })?;
    for field in &portal.affiliation_fields {
        listen(field, "change", {
            let portal = portal.clone();
            move |_| portal.render_affiliations()
        })?;
    }
    for (target, event) in [
        (portal.search.as_ref(), "input"),
        (portal.branch.as_ref(), "change"),
    ] {
        listen(target, event, {
            let portal = portal.clone();
            move |_| portal.render_list()
        })?;
    }
    listen(&portal.signup, "submit", {
        let portal = portal.clone();
        move |event| portal.submit_signup(event)
    })?;
    listen(&portal.create, "submit", {
        let portal = portal.clone();
        move |event| portal.submit_create(event)
    })?;
    listen(&portal.connection_form, "submit", {
        let portal = portal.clone();
        move |event| portal.submit_connection(event)
    })?;
    listen(&portal.connection_dialog, "close", {
        let portal = portal.clone();
        move |_| portal.connection_token.set_value("")
    })?;
    portal.render();
    Ok(())
}
