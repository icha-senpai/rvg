//! Connection and subscriptions for the optional live Operations preview.
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{Arc, Mutex},
};

use spacetimedb_sdk::{DbContext, Table};
use wasm_bindgen_futures::spawn_local;

#[rustfmt::skip]
#[allow(dead_code, unused_imports, clippy::all)] // Generated bindings cover the whole module.
#[path = "../../../packages/generated/rust/mod.rs"]
mod bindings;

use bindings::{
    DbConnection, VisibleOperationsTableAccess, leave_operation,
    signup_for_operation_with_preferences, visible_operationsQueryTableAccess,
};
pub(super) use bindings::{OperationKind, OperationStatus, VisibleOperation};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Sample,
    Connecting,
    Ready,
    Reconnecting,
    Unavailable,
}

impl Phase {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Sample => "Preview · sample operations",
            Self::Connecting => "Connecting to SpaceTimeDB…",
            Self::Ready => "Live · SpaceTimeDB",
            Self::Reconnecting => "Reconnecting to SpaceTimeDB…",
            Self::Unavailable => {
                "Live connection unavailable. Check the database and token, then reconnect."
            }
        }
    }
}

pub(super) struct Config {
    uri: String,
    database: String,
    token: String,
}

impl Config {
    pub(super) fn new(uri: String, database: String, token: String) -> Result<Self, &'static str> {
        let url = web_sys::Url::new(uri.trim()).map_err(|_| "Enter a valid server URL.")?;
        let loopback = matches!(url.hostname().as_str(), "localhost" | "127.0.0.1" | "[::1]");
        if !(url.protocol() == "https:" || (loopback && url.protocol() == "http:"))
            || !url.username().is_empty()
            || !url.password().is_empty()
            || url.pathname() != "/"
            || !url.search().is_empty()
            || !url.hash().is_empty()
        {
            return Err(
                "Use an HTTPS server origin, or HTTP on localhost (no path or credentials).",
            );
        }
        let database = database.trim();
        if database.is_empty()
            || !database
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            return Err("Enter a database name or identity.");
        }
        let token = token.trim();
        if token.is_empty() || token.chars().any(char::is_whitespace) {
            return Err("Enter a valid access token for this database.");
        }
        Ok(Self {
            uri: url.origin(),
            database: database.into(),
            token: token.into(),
        })
    }
}

// SDK callbacks run while a message is being applied. Record notifications only;
// the portal reads the cache after the entire message has finished.
#[derive(Default)]
struct Signals {
    applied: bool,
    changed: bool,
    failed: bool,
    interrupted: bool,
    result: Option<Result<(), String>>,
}

struct Session {
    db: DbConnection,
    signals: Arc<Mutex<Signals>>,
}

#[derive(Default)]
pub(super) struct Live {
    generation: Cell<u64>,
    phase: Cell<Phase>,
    session: RefCell<Option<Rc<Session>>>,
    pending: Cell<bool>,
    notice: RefCell<String>,
}

impl Live {
    pub(super) fn phase(&self) -> Phase {
        self.phase.get()
    }

    pub(super) fn pending(&self) -> bool {
        self.pending.get()
    }

    pub(super) fn notice(&self) -> String {
        self.notice.borrow().clone()
    }

    pub(super) fn use_samples(&self) {
        self.generation.set(self.generation.get() + 1);
        if let Some(session) = self.session.take() {
            let _ = session.db.disconnect();
        }
        self.phase.set(Phase::Sample);
        self.pending.set(false);
        self.notice.borrow_mut().clear();
    }

    pub(super) fn connect(self: &Rc<Self>, config: Config, render: impl Fn() + 'static) {
        self.use_samples();
        self.phase.set(Phase::Connecting);
        render();
        let generation = self.generation.get();
        let live = self.clone();
        spawn_local(async move {
            let result = open(config).await;
            if live.generation.get() != generation {
                if let Ok(session) = result {
                    session.stop();
                }
                return;
            }
            let Ok(session) = result else {
                live.phase.set(Phase::Unavailable);
                render();
                return;
            };
            let session = Rc::new(session);
            live.session.replace(Some(session.clone()));
            loop {
                let step = session.db.advance_one_message_async().await;
                if live.generation.get() != generation {
                    // Drain the disconnect queued by use_samples, even if another
                    // message arrived first while this task was waiting.
                    let _ = session.db.frame_tick();
                    return;
                }
                let signals = std::mem::take(&mut *session.signals.lock().unwrap());
                if step.is_err() || signals.failed {
                    if signals.failed {
                        session.stop();
                    }
                    live.session.take();
                    live.mark_interrupted();
                    live.phase.set(Phase::Unavailable);
                    render();
                    return;
                }
                if signals.interrupted {
                    live.mark_interrupted();
                    live.phase.set(Phase::Reconnecting);
                    render();
                    continue;
                }
                // The transport reconnects before its subscriptions are replayed.
                // Only the applied snapshot permits reads or new signup writes.
                if signals.applied {
                    live.phase.set(Phase::Ready);
                }
                let completed = signals.result.is_some();
                if let Some(result) = signals.result {
                    live.pending.set(false);
                    *live.notice.borrow_mut() = result.err().unwrap_or_default();
                }
                if signals.applied || signals.changed || completed {
                    render();
                }
            }
        });
    }

    fn mark_interrupted(&self) {
        if self.pending.replace(false) {
            *self.notice.borrow_mut() =
                "Connection lost during signup change. Check your status before retrying.".into();
        }
    }

    pub(super) fn operations(&self) -> Vec<VisibleOperation> {
        if self.phase() != Phase::Ready {
            return Vec::new();
        }
        self.session
            .borrow()
            .as_ref()
            .map_or_else(Vec::new, |session| {
                session.db.db.visible_operations().iter().collect()
            })
    }

    pub(super) fn change_signup(&self, id: u64, preferences: Option<Vec<u64>>) {
        if self.pending() || self.phase() != Phase::Ready {
            return;
        }
        let session = self.session.borrow();
        let Some(session) = session.as_ref() else {
            return;
        };
        let signals = session.signals.clone();
        let complete = move |_: &bindings::ReducerEventContext,
                             result: Result<Result<(), String>, _>| {
            signals.lock().unwrap().result = Some(
                result.unwrap_or_else(|_| Err("Signup change could not be confirmed.".into())),
            );
        };
        let result = if let Some(preferences) = preferences {
            session
                .db
                .reducers
                .signup_for_operation_with_preferences_then(id, preferences, None, complete)
        } else {
            let Some(signup) = session
                .db
                .db
                .visible_operations()
                .iter()
                .find(|row| row.id == id)
                .and_then(|row| row.my_signup)
                .filter(|row| row.signed_off_at.is_none())
            else {
                return;
            };
            session
                .db
                .reducers
                .leave_operation_then(id, signup.joined_at, complete)
        };
        self.pending.set(result.is_ok());
        *self.notice.borrow_mut() = if result.is_ok() {
            String::new()
        } else {
            "Could not send the signup change. Try again after reconnecting.".into()
        };
    }
}

impl Session {
    fn stop(&self) {
        let _ = self.db.disconnect();
        let _ = self.db.frame_tick();
    }
}

async fn open(config: Config) -> spacetimedb_sdk::Result<Session> {
    let signals = Arc::new(Mutex::new(Signals::default()));
    let db = DbConnection::builder()
        .with_uri(config.uri.as_str())
        .with_database_name(config.database)
        .with_token(Some(config.token))
        .with_automatic_reconnect()
        .on_disconnect({
            let signals = signals.clone();
            move |_, _, next| signals.lock().unwrap().interrupted = next.is_some()
        })
        .on_connect({
            let signals = signals.clone();
            move |db, _, _| {
                // These views have no primary key: changes arrive as insert/delete.
                db.db.visible_operations().on_insert({
                    let signals = signals.clone();
                    move |_, _| signals.lock().unwrap().changed = true
                });
                db.db.visible_operations().on_delete({
                    let signals = signals.clone();
                    move |_, _| signals.lock().unwrap().changed = true
                });
                db.subscription_builder()
                    .on_applied({
                        let signals = signals.clone();
                        move |_| signals.lock().unwrap().applied = true
                    })
                    .on_error(move |_, _| signals.lock().unwrap().failed = true)
                    .add_query(|q| q.from.visible_operations())
                    .subscribe();
            }
        })
        .build()
        .await?;
    Ok(Session { db, signals })
}
