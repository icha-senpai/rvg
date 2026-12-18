use std::sync::{Arc, Mutex};

use spacetimedb_sdk::{DbContext, Table};

use crate::bindings::{
    DbConnection, OperationStatus, VisibleOperation, VisibleOperationsTableAccess, leave_operation,
    signup_for_operation_with_preferences, visible_operationsQueryTableAccess,
};

pub struct Config {
    origin: String,
    database: String,
    token: String,
}

impl Config {
    pub fn new(host: &str, database: &str, token: &str) -> Result<Self, String> {
        let url = url::Url::parse(host.trim()).map_err(|_| "Enter a valid server origin.")?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if !(url.scheme() == "https" || (local && url.scheme() == "http"))
            || url.host_str().is_none()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err("Use a trusted HTTPS origin or HTTP on loopback, without a path.".into());
        }
        let database = database.trim();
        if database.is_empty()
            || !database
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err("Enter the database name or identity.".into());
        }
        let token = token.trim();
        if token.is_empty() || token.chars().any(char::is_whitespace) {
            return Err("Enter a short-lived Horizon member token.".into());
        }
        Ok(Self {
            origin: url.origin().ascii_serialization(),
            database: database.into(),
            token: token.into(),
        })
    }

    pub fn database(&self) -> &str {
        &self.database
    }
}

// Notify the UI after the SDK has applied an entire message. In particular, the
// unkeyed Operations view can delete and insert the same operation in one update.
#[derive(Default)]
struct Signals {
    applied: bool,
    changed: bool,
    disconnected: bool,
    subscription_failed: bool,
    result: Option<Result<(), String>>,
}

pub struct Session {
    db: DbConnection,
    signals: Arc<Mutex<Signals>>,
}

pub(super) enum Update {
    Applied,
    Changed,
    Reconnecting,
    Unavailable,
    Command(Result<(), String>),
}

pub async fn connect(config: Config) -> Result<Session, String> {
    let signals = Arc::new(Mutex::new(Signals::default()));
    let builder = DbConnection::builder()
        .with_uri(config.origin.as_str())
        .with_database_name(config.database)
        .with_token(Some(config.token))
        .with_automatic_reconnect()
        .on_disconnect({
            let signals = signals.clone();
            move |_, _, next| signals.lock().unwrap().disconnected = next.is_some()
        })
        .on_connect({
            let signals = signals.clone();
            move |db, _, _| {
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
                    .on_error(move |_, _| signals.lock().unwrap().subscription_failed = true)
                    .add_query(|q| q.from.visible_operations())
                    .subscribe();
            }
        });
    #[cfg(not(target_arch = "wasm32"))]
    let result = builder.build();
    #[cfg(target_arch = "wasm32")]
    let result = {
        // Follow CrabTime: install the browser socket listener in a microtask
        // so the first frame cannot get ahead of GPUI's task scheduler.
        let (sender, receiver) = futures_channel::oneshot::channel();
        wasm_bindgen_futures::spawn_local(async move {
            let _ = sender.send(builder.build().await);
        });
        receiver
            .await
            .map_err(|_| "Browser connection task ended.")?
    };
    // SDK transport errors may contain a temporary WebSocket credential.
    let db = result
        .map_err(|_| "Connection failed. Check the server, database, and token.".to_owned())?;
    Ok(Session { db, signals })
}

impl Session {
    pub(super) async fn update(&self) -> Update {
        loop {
            let step = self.db.advance_one_message_async().await;
            let signals = std::mem::take(&mut *self.signals.lock().unwrap());
            if step.is_err() || signals.subscription_failed {
                return Update::Unavailable;
            }
            if signals.disconnected {
                return Update::Reconnecting;
            }
            if signals.applied {
                return Update::Applied;
            }
            if let Some(result) = signals.result {
                return Update::Command(result);
            }
            if signals.changed {
                return Update::Changed;
            }
        }
    }

    pub(super) fn operations(&self) -> Vec<VisibleOperation> {
        let mut rows: Vec<_> = self
            .db
            .db
            .visible_operations()
            .iter()
            .filter(|op| {
                matches!(
                    op.status,
                    OperationStatus::Published | OperationStatus::InProgress
                )
            })
            .collect();
        rows.sort_by_key(|op| (op.starts_at, op.id));
        rows
    }

    pub(super) fn signup(&self, operation_id: u64, roles: Vec<u64>) -> Result<(), &'static str> {
        let signals = self.signals.clone();
        self.db
            .reducers
            .signup_for_operation_with_preferences_then(
                operation_id,
                roles,
                None,
                move |_, result| {
                    signals.lock().unwrap().result = Some(result.unwrap_or_else(|_| {
                        Err("Signup not confirmed. Check the operation before retrying.".into())
                    }));
                },
            )
            .map_err(|_| "Couldn't send the signup.")
    }

    pub(super) fn signoff(&self, operation_id: u64) -> Result<(), &'static str> {
        let joined = self
            .db
            .db
            .visible_operations()
            .iter()
            .find(|op| op.id == operation_id)
            .and_then(|op| op.my_signup)
            .filter(|signup| signup.signed_off_at.is_none())
            .ok_or("No active signup.")?;
        let signals = self.signals.clone();
        self.db
            .reducers
            .leave_operation_then(operation_id, joined.joined_at, move |_, result| {
                signals.lock().unwrap().result = Some(result.unwrap_or_else(|_| {
                    Err("Sign-off not confirmed. Check the operation before retrying.".into())
                }));
            })
            .map_err(|_| "Couldn't send the sign-off.")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.db.disconnect();
        let _ = self.db.frame_tick();
    }
}
