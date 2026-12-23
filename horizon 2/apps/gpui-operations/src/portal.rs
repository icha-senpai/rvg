mod chrome;
mod databank;
mod drawer;
mod motion;
mod operations;
mod platform;
mod schedule;
mod studio;

use std::{borrow::Cow, cell::Cell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, Div, Entity, FocusHandle, ScrollHandle, Task,
    TitlebarOptions, Window, WindowBounds, WindowOptions, canvas, div, point, prelude::*, px, rgb,
    size,
};

use crate::{
    databank::Page as DatabankPage,
    input::TextField,
    model::{Draft, Field, Operation, Route, Select, Signup, samples},
    style::{Tone, button},
    transport::{Config, Session, Update, connect},
};
use drawer::OperationDrawer;
use motion::{CardSlide, Slide};
use schedule::{Picker, ScheduleAction};
use studio::{Studio, StudioAction};
use web_time::Instant;

pub fn open(cx: &mut App, config: Option<Config>, trace: bool) {
    crabtime_studio::bind_keys(cx);
    if cx
        .text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../Inter-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../Inter-SemiBold.ttf")),
            Cow::Borrowed(include_bytes!("../Inter-Bold.ttf")),
        ])
        .is_err()
    {
        platform::log("Could not register Inter.");
    }
    let bounds = Bounds::centered(None, size(px(1440.), px(950.)), cx);
    let opening = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(360.), px(450.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Horizon Interstellar · Portal Preview".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            cx.new(|cx| {
                let initial = if config.is_some() {
                    Route::Operations
                } else {
                    platform::initial_route()
                };
                let mut portal = Portal::new(initial, trace, window, cx);
                if let Some(config) = config {
                    portal.start_live(config, cx);
                }
                portal
            })
        },
    );
    cx.spawn(async move |cx| -> gpui::Result<()> {
        platform::listen_for_history(opening.await?, cx.clone());
        Ok(())
    })
    .detach_and_log_err(cx);
    cx.activate(true);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Action {
    Go(Route),
    Nav(Route),
    ToggleOperation(Route),
    DatabankOpen(DatabankPage),
    DatabankToggle(DatabankPage),
    DatabankBrowse,
    Studio(StudioAction),
    Skip,
    OpenCreator,
    EditOperation(u64),
    DismissDrawer,
    CancelDrawer,
    EditDraft,
    Rail,
    Inbox,
    Profile,
    ConnectSettings,
    Connect,
    UseSamples,
    Filter(bool),
    Select(Select),
    Choose(Select, usize),
    Schedule(ScheduleAction),
    Join(u64),
    Leave(u64),
    Role(u64),
    Ship(Option<usize>),
    ConfirmSignup,
    AddRole,
    RemoveRole(usize),
    AllowShips,
    Preview,
    Publish,
    Close,
    CopyLink,
    CopyFromDialog,
    SelectText,
    Calendar,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Live {
    Samples,
    Connecting,
    Ready,
    Reconnecting,
    Offline,
}

impl Live {
    fn label(self) -> &'static str {
        match self {
            Self::Samples => "Sample data",
            Self::Connecting => "Connecting",
            Self::Ready => "Live",
            Self::Reconnecting => "Reconnecting · waiting for fresh data",
            Self::Offline => "Offline",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Account {
    Inbox,
    Profile,
}
enum Popup {
    Signup(u64, Signup),
    Connection,
    Select(Select),
    Schedule(Picker),
    Share,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layer {
    Main,
    Drawer,
    Popup,
}

struct Portal {
    route: Route,
    page_entrance: Option<Slide>,
    rail: Option<bool>,
    rail_slide: Option<Slide>,
    card_slides: HashMap<Route, CardSlide>,
    account: Option<Account>,
    popup: Option<Popup>,
    joined_only: bool,
    filter: usize,
    fields: HashMap<Field, Entity<TextField>>,
    draft: Draft,
    draft_view: Option<Operation>,
    drawer: Option<OperationDrawer>,
    drawer_scroll: ScrollHandle,
    drawer_focus: FocusHandle,
    sample: Vec<Operation>,
    live: Live,
    database: String,
    session: Option<Rc<Session>>,
    driver: Option<Task<()>>,
    pending: Option<u64>,
    notice: String,
    dialog_notice: String,
    role_notice: &'static str,
    creator_notice: &'static str,
    trace: bool,
    scroll: ScrollHandle,
    linked_operation: Rc<Cell<Option<Route>>>,
    databank_scroll: ScrollHandle,
    databank_expanded: HashMap<DatabankPage, bool>,
    databank_browse: bool,
    studio: Studio,
    modal_scroll: ScrollHandle,
    root_focus: FocusHandle,
    modal_focus: FocusHandle,
    main_focus: FocusHandle,
    controls: HashMap<Action, FocusHandle>,
    focus_after_render: Option<Action>,
    focused_layer: Vec<FocusHandle>,
    reveal_focus: Rc<Cell<bool>>,
    layer: Layer,
    restore: Option<Action>,
}

impl Portal {
    fn new(route: Route, trace: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let creator_link = route.opens_creator();
        let route = if creator_link {
            Route::Operations
        } else {
            route
        };
        let fields = Field::all()
            .map(|field| {
                let entity = cx.new(|cx| TextField::new(field, cx));
                if matches!(field, Field::Search | Field::DatabankSearch) {
                    cx.observe(&entity, |_, _, cx| cx.notify()).detach();
                }
                (field, entity)
            })
            .collect();
        let root_focus = cx.focus_handle();
        window.focus(&root_focus, cx);
        Self {
            route,
            page_entrance: None,
            rail: None,
            rail_slide: None,
            card_slides: HashMap::new(),
            account: None,
            popup: None,
            joined_only: false,
            filter: 0,
            fields,
            draft: Draft::default(),
            draft_view: None,
            drawer: creator_link.then(|| OperationDrawer::new(None)),
            drawer_scroll: ScrollHandle::new(),
            drawer_focus: cx.focus_handle(),
            sample: samples(),
            live: Live::Samples,
            database: String::new(),
            session: None,
            driver: None,
            pending: None,
            notice: String::new(),
            dialog_notice: String::new(),
            role_notice: "",
            creator_notice: "",
            trace,
            scroll: ScrollHandle::new(),
            linked_operation: Rc::new(Cell::new(
                matches!(route, Route::Details { .. }).then_some(route),
            )),
            databank_scroll: ScrollHandle::new(),
            databank_expanded: HashMap::new(),
            databank_browse: false,
            studio: Studio::default(),
            modal_scroll: ScrollHandle::new(),
            root_focus,
            modal_focus: cx.focus_handle(),
            main_focus: cx.focus_handle(),
            controls: HashMap::new(),
            focus_after_render: creator_link.then_some(Action::DismissDrawer),
            focused_layer: Vec::new(),
            reveal_focus: Rc::new(Cell::new(false)),
            layer: Layer::Main,
            restore: None,
        }
    }

    fn rows(&self) -> Vec<Operation> {
        match self.live {
            Live::Samples => self.sample.clone(),
            Live::Ready => self.session.as_ref().map_or_else(Vec::new, |client| {
                client
                    .operations()
                    .into_iter()
                    .filter_map(Operation::from_live)
                    .collect()
            }),
            _ => Vec::new(),
        }
    }

    fn operation(&self, id: u64) -> Option<Operation> {
        self.rows().into_iter().find(|op| op.id == id)
    }

    fn value<'a>(&self, field: Field, cx: &'a App) -> &'a str {
        self.fields[&field].read(cx).value()
    }

    fn clear(&self, field: Field, value: &str, window: &Window, cx: &mut Context<Self>) {
        self.fields[&field].update(cx, |input, cx| input.set(value, window, cx));
    }

    fn go(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(route, window, cx);
        platform::write_hash(route);
    }

    fn navigate(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        if route.opens_creator() {
            if !matches!(self.route, Route::Operations | Route::Details { .. }) {
                self.navigate(Route::Operations, window, cx);
            }
            self.open_operation_drawer(None, window, cx);
            cx.notify();
            return;
        }
        if self.route != route
            && let Some(drawer) = &mut self.drawer
        {
            drawer.close(None);
        }
        if matches!(self.popup, Some(Popup::Connection)) {
            self.clear(Field::Token, "", window, cx);
        }
        if let Route::Databank(page) = route {
            // Opening a deep link (or going back to it) reveals its ancestors.
            self.databank_expanded
                .retain(|branch, open| *open || !branch.contains(page));
            self.databank_browse = false;
        }
        if self.route != route {
            self.studio.close();
        }
        let within_operations = matches!(self.route, Route::Operations | Route::Details { .. })
            && matches!(route, Route::Operations | Route::Details { .. });
        let focus = match (route, self.route) {
            (Route::Operations, previous @ Route::Details { .. }) => {
                Some(Action::ToggleOperation(previous))
            }
            _ => None,
        };
        // Direct links and browser history restore a settled card immediately.
        self.card_slides.clear();
        if self.route.section() != route.section() {
            self.page_entrance =
                (!platform::reduced_motion()).then(|| Slide::new(0., true, Instant::now()));
        }
        self.route = route;
        self.linked_operation
            .set(matches!(route, Route::Details { .. }).then_some(route));
        self.account = None;
        self.popup = None;
        self.restore = None;
        self.focus_after_render = focus;
        self.notice.clear();
        if !within_operations {
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        window.focus(&self.root_focus, cx);
        cx.notify();
    }

    fn rail_expanded(&self, compact: bool) -> bool {
        self.rail.unwrap_or(!compact && !self.route.is_databank())
    }

    fn start_live(&mut self, config: Config, cx: &mut Context<Self>) {
        self.database = config.database().into();
        self.driver = None;
        self.session = None;
        self.live = Live::Connecting;
        self.pending = None;
        #[cfg(not(target_arch = "wasm32"))]
        let connecting = cx.background_executor().spawn(connect(config));
        #[cfg(target_arch = "wasm32")]
        let connecting = connect(config);
        self.driver = Some(cx.spawn(async move |view, cx| {
            let session = match connecting.await {
                Ok(session) => Rc::new(session),
                Err(message) => {
                    let _ = view.update(cx, |portal, cx| {
                        portal.live = Live::Offline;
                        portal.notice = message;
                        portal.emit_trace();
                        cx.notify();
                    });
                    return;
                }
            };
            if view
                .update(cx, |portal, _| portal.session = Some(session.clone()))
                .is_err()
            {
                return;
            }
            loop {
                let update = session.update().await;
                let ended = matches!(update, Update::Unavailable);
                if view
                    .update(cx, |portal, cx| {
                        portal.apply(update);
                        portal.emit_trace();
                        cx.notify();
                    })
                    .is_err()
                    || ended
                {
                    return;
                }
            }
        }));
    }

    fn apply(&mut self, update: Update) {
        match update {
            Update::Applied => self.live = Live::Ready,
            Update::Changed => {}
            Update::Command(result) => {
                self.notice = result.err().unwrap_or_default();
                if let Some(id) = self.pending.take() {
                    self.focus_signup(id);
                }
            }
            Update::Reconnecting | Update::Unavailable => {
                self.live = if matches!(update, Update::Unavailable) {
                    self.session = None;
                    Live::Offline
                } else {
                    Live::Reconnecting
                };
                if matches!(self.popup, Some(Popup::Signup(..))) {
                    self.popup = None;
                }
                if self.pending.take().is_some() {
                    self.notice = "Connection lost during a signup change. Check the refreshed operation before retrying.".into();
                } else if self.live == Live::Offline {
                    self.notice =
                        "Connection ended. Open Connection settings to reconnect or use samples."
                            .into();
                }
                self.focus_after_render = Some(Action::ConnectSettings);
            }
        }
    }

    fn emit_trace(&self) {
        if self.trace {
            let counts = self
                .rows()
                .iter()
                .map(|op| format!("{}:{}:{}", op.id, op.count(), op.signup.is_some()))
                .collect::<Vec<_>>()
                .join(",");
            platform::log(&format!("{} operations={counts}", self.live.label()));
        }
    }

    fn focus_signup(&mut self, id: u64) {
        self.focus_after_render = self.operation(id).map(|op| {
            if op.signup.is_some() {
                Action::Leave(id)
            } else if op.can_join() {
                Action::Join(id)
            } else {
                Action::ToggleOperation(op.route())
            }
        });
    }

    fn show_popup(
        &mut self,
        popup: Popup,
        source: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.account = None;
        self.popup = Some(popup);
        self.restore = Some(source);
        self.dialog_notice.clear();
        self.modal_scroll.set_offset(point(px(0.), px(0.)));
        window.focus(&self.modal_focus, cx);
    }

    fn close_popup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.popup, Some(Popup::Connection)) {
            self.clear(Field::Token, "", window, cx);
        }
        self.popup = None;
        self.focus_after_render = self.restore.take();
        window.focus(&self.root_focus, cx);
    }

    fn change_signup(&mut self, id: u64, signup: Option<Signup>) {
        match self.live {
            Live::Samples => {
                if let Some(op) = self.sample.iter_mut().find(|op| op.id == id)
                    && (signup.is_none() || op.can_join())
                {
                    op.signup = signup;
                }
                self.focus_signup(id);
            }
            Live::Ready if self.pending.is_none() => {
                let Some(session) = &self.session else { return };
                let result = if let Some(signup) = signup {
                    session.signup(id, signup.preferences.into_iter().collect())
                } else {
                    session.signoff(id)
                };
                self.pending = result.is_ok().then_some(id);
                self.notice = result.err().unwrap_or_default().into();
            }
            _ => {}
        }
        self.emit_trace();
    }

    fn selected(&self, select: Select) -> usize {
        match select {
            Select::Filter => self.filter,
            Select::Branch => self.draft.branch,
            Select::Kind => self.draft.kind,
            Select::Difficulty => self.draft.difficulty,
            Select::Affiliation(index) => self.draft.affiliations[index],
        }
    }

    fn action(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Action::Go(route) | Action::Nav(route) => {
                if matches!(action, Action::Nav(Route::Databank(_)))
                    && window.viewport_size().width <= px(760.)
                {
                    self.rail = Some(false);
                }
                self.go(route, window, cx);
            }
            Action::OpenCreator => self.open_operation_drawer(None, window, cx),
            Action::EditOperation(id) => self.open_operation_drawer(Some(id), window, cx),
            Action::DismissDrawer | Action::CancelDrawer => self.close_operation_drawer(window, cx),
            Action::EditDraft => {
                self.resume_operation_form();
            }
            Action::ToggleOperation(route @ Route::Details { .. }) => {
                self.linked_operation.set(None);
                let next = if self.route == route {
                    Route::Operations
                } else {
                    route
                };
                self.slide_operation_cards(next);
                self.route = next;
                platform::write_hash(self.route);
                // Keep the disclosure focused and in view if closing a card
                // above it moved this summary during layout.
                self.focus_after_render = Some(action);
            }
            Action::ToggleOperation(_) => {}
            Action::DatabankOpen(page) => self.go(Route::Databank(page), window, cx),
            Action::DatabankBrowse => self.databank_browse = !self.databank_browse,
            Action::Studio(action) => self.studio_action(action, window, cx),
            Action::DatabankToggle(branch) => {
                if let Route::Databank(page) = self.route {
                    let state = self
                        .databank_expanded
                        .entry(branch)
                        .or_insert_with(|| branch.contains(page));
                    *state = !*state;
                }
            }
            Action::Skip => window.focus(&self.main_focus, cx),
            Action::Rail => {
                let narrow = window.viewport_size().width <= px(760.);
                self.rail = Some(!self.rail_expanded(narrow));
            }
            Action::Inbox | Action::Profile => {
                let next = if action == Action::Inbox {
                    Account::Inbox
                } else {
                    Account::Profile
                };
                self.account = (self.account != Some(next)).then_some(next);
            }
            Action::ConnectSettings => {
                self.show_popup(Popup::Connection, action, window, cx);
                if let Some(field) = self.fields.get(&Field::Server) {
                    let focus = field.read(cx).focus.clone();
                    window.on_next_frame(move |window, cx| window.focus(&focus, cx));
                }
            }
            Action::Connect => {
                let result = Config::new(
                    self.value(Field::Server, cx),
                    self.value(Field::Database, cx),
                    self.value(Field::Token, cx),
                );
                match result {
                    Ok(config) => {
                        let target = if matches!(self.route, Route::Details { live: true, .. }) {
                            self.route
                        } else {
                            Route::Operations
                        };
                        self.close_popup(window, cx);
                        self.go(target, window, cx);
                        self.start_live(config, cx);
                    }
                    Err(message) => self.dialog_notice = message,
                }
            }
            Action::UseSamples => {
                self.driver = None;
                self.session = None;
                self.pending = None;
                self.live = Live::Samples;
                self.close_popup(window, cx);
                self.go(Route::Operations, window, cx);
            }
            Action::Filter(joined) => self.joined_only = joined,
            Action::Select(select) => {
                self.show_popup(Popup::Select(select), action, window, cx);
                self.focus_after_render = Some(Action::Choose(select, self.selected(select)));
            }
            Action::Choose(select, index) => {
                match select {
                    Select::Filter => self.filter = index,
                    Select::Branch => self.draft.branch = index,
                    Select::Kind => self.draft.kind = index,
                    Select::Difficulty => self.draft.difficulty = index,
                    Select::Affiliation(group) => self.draft.affiliations[group] = index,
                }
                self.close_popup(window, cx);
            }
            Action::Schedule(choice) => self.schedule_action(choice, window, cx),
            Action::Join(id) => {
                if let Some(op) = self.operation(id).filter(Operation::can_join) {
                    self.show_popup(Popup::Signup(id, Signup::default()), action, window, cx);
                    self.focus_after_render = Some(
                        op.roles
                            .first()
                            .map_or(Action::ConfirmSignup, |role| Action::Role(role.id)),
                    );
                }
            }
            Action::Leave(id) => self.change_signup(id, None),
            Action::Role(role) => {
                if let Some(Popup::Signup(_, signup)) = self.popup.as_mut()
                    && !signup.preferences.insert(role)
                {
                    signup.preferences.remove(&role);
                }
            }
            Action::Ship(ship) => {
                if let Some(Popup::Signup(_, signup)) = self.popup.as_mut() {
                    signup.ship = ship;
                }
            }
            Action::ConfirmSignup => {
                if let Some(Popup::Signup(id, signup)) = self.popup.take() {
                    self.close_popup(window, cx);
                    if self.operation(id).is_some_and(|op| op.can_join()) {
                        self.change_signup(id, Some(signup));
                    }
                }
            }
            Action::AddRole => {
                let role = self.value(Field::Role, cx).to_owned();
                match self.draft.add_role(&role) {
                    Ok(()) => {
                        self.clear(Field::Role, "", window, cx);
                        self.role_notice = "";
                    }
                    Err(message) => self.role_notice = message,
                }
            }
            Action::RemoveRole(index) => {
                if index < self.draft.roles.len() {
                    self.draft.roles.remove(index);
                    self.role_notice = "";
                }
            }
            Action::AllowShips => self.draft.allow_ships = !self.draft.allow_ships,
            Action::Preview | Action::Publish => self.submit_operation(action, window, cx),
            Action::Close => {
                if self.popup.is_some() {
                    self.close_popup(window, cx);
                } else if self.drawer.is_some() {
                    self.close_operation_drawer(window, cx);
                } else {
                    self.account = None;
                }
            }
            Action::CopyLink => {
                let link = platform::link(self.route);
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(link.clone()));
                // Show a selectable fallback even when the browser blocks clipboard writes.
                self.clear(Field::Share, &link, window, cx);
                self.show_popup(Popup::Share, action, window, cx);
                let focus = self.fields[&Field::Share].read(cx).focus.clone();
                window.on_next_frame(move |window, cx| window.focus(&focus, cx));
            }
            Action::CopyFromDialog => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                    self.value(Field::Share, cx).to_string(),
                ));
                self.close_popup(window, cx);
            }
            Action::SelectText => {
                let text = match self.route {
                    Route::Details { id, .. } => self.operation(id).map(|op| op.briefing_text()),
                    Route::Databank(page) => self.databank_text(page, cx),
                    _ => None,
                };
                if let Some(text) = text
                    && !platform::select_text(&text)
                {
                    self.notice = "Could not open the text selection dialog.".into();
                }
            }
            Action::Calendar => {
                if let Route::Details { id, .. } = self.route
                    && let Some(op) = self.operation(id)
                {
                    platform::save_calendar(id, op.calendar(), cx);
                }
            }
        }
        cx.notify();
    }

    fn field(&mut self, field: Field, cx: &App) -> Div {
        let entity = self.fields[&field].clone();
        let focus = entity.read(cx).focus.clone();
        if self.layer != Layer::Main && self.layer == self.active_layer() {
            self.focused_layer.push(focus.clone());
        }
        div()
            .relative()
            .min_w_0()
            .w_full()
            .child(entity)
            .child(self.focus_bounds(focus, field == Field::DatabankSearch))
    }

    fn control(
        &mut self,
        item: Div,
        action: Action,
        label: impl Into<gpui::SharedString>,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = gpui::SharedString::from(format!("{action:?}"));
        let enabled = enabled
            && self.layer == self.active_layer()
            && !self
                .drawer
                .as_ref()
                .is_some_and(OperationDrawer::is_closing);
        let (role, checked) = match action {
            Action::Role(id) => (gpui::Role::CheckBox, self.popup.as_ref().is_some_and(|popup| matches!(popup, Popup::Signup(_, signup) if signup.preferences.contains(&id)))),
            Action::Ship(ship) => (gpui::Role::RadioButton, self.popup.as_ref().is_some_and(|popup| matches!(popup, Popup::Signup(_, signup) if signup.ship == ship))),
            Action::AllowShips => (gpui::Role::CheckBox, self.draft.allow_ships),
            Action::Filter(joined) => (gpui::Role::RadioButton, self.joined_only == joined),
            _ => (gpui::Role::Button, false),
        };
        let expanded = match (action, self.route) {
            (Action::ToggleOperation(route), selected) => Some(route == selected),
            (Action::DatabankToggle(branch), Route::Databank(page)) => {
                Some(self.databank_branch_open(branch, page, ""))
            }
            (Action::DatabankBrowse, _) => Some(self.databank_browse),
            (Action::Rail, _) => Some(self.rail_expanded(window.viewport_size().width <= px(760.))),
            (Action::OpenCreator, _) => Some(self.drawer.is_some()),
            _ => None,
        };
        let item = item
            .id(key.clone())
            .role(role)
            .when_some(expanded, |item, open| item.aria_expanded(open))
            .when(role != gpui::Role::Button, |item| {
                item.aria_toggled(if checked {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
            })
            .aria_label(label.into())
            .accessibility_id(key);
        if !enabled {
            return item.into_any_element();
        }
        let focus = self
            .controls
            .entry(action)
            .or_insert_with(|| {
                cx.focus_handle()
                    .tab_index(if action == Action::Skip { -1 } else { 0 })
                    .tab_stop(true)
            })
            .clone();
        if self.layer != Layer::Main {
            self.focused_layer.push(focus.clone());
        }
        if self.focus_after_render == Some(action) {
            self.focus_after_render = None;
            let target = focus.clone();
            let reveal = self.reveal_focus.clone();
            window.on_next_frame(move |window, cx| {
                if matches!(action, Action::ToggleOperation(_)) {
                    reveal.set(true);
                    window.refresh();
                }
                window.focus(&target, cx);
            });
        }
        item.track_focus(&focus)
            .when(
                !matches!(
                    action,
                    Action::Skip
                        | Action::Rail
                        | Action::Inbox
                        | Action::Profile
                        | Action::Nav(_)
                        | Action::DismissDrawer
                        | Action::CancelDrawer
                        | Action::EditDraft
                        | Action::Preview
                        | Action::Publish
                ),
                |item| {
                    item.child(self.focus_bounds(
                        focus,
                        matches!(action, Action::DatabankOpen(_) | Action::DatabankToggle(_)),
                    ))
                },
            )
            .cursor_pointer()
            .focus_visible(move |s| {
                let s = s.border_1().border_color(rgb(crate::style::CYAN));
                if action == Action::Skip {
                    s.opacity(1.)
                } else {
                    s
                }
            })
            .hover(|s| s.text_color(rgb(crate::style::CYAN)))
            .on_click(cx.listener(move |this, _, window, cx| this.action(action, window, cx)))
            .into_any_element()
    }

    fn button(
        &mut self,
        action: Action,
        label: impl Into<gpui::SharedString>,
        tone: Tone,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = label.into();
        self.control(
            button(tone).child(label.clone()),
            action,
            label,
            true,
            window,
            cx,
        )
    }

    fn tab(&self, reverse: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal_focus.set(true);
        if self.active_layer() == Layer::Main {
            if reverse {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        } else if !self.focused_layer.is_empty() {
            let n = self.focused_layer.len();
            let current = self
                .focused_layer
                .iter()
                .position(|focus| focus.is_focused(window));
            let index = if reverse {
                current.map_or(n - 1, |index| (index + n - 1) % n)
            } else {
                current.map_or(0, |index| (index + 1) % n)
            };
            window.focus(&self.focused_layer[index], cx);
        }
    }

    fn focus_bounds(&self, focus: FocusHandle, databank_nav: bool) -> impl IntoElement + use<> {
        let pending = self.reveal_focus.clone();
        let scroll = self.scroll.clone();
        let nav_scroll = self.databank_scroll.clone();
        let overlay_scroll = match self.layer {
            Layer::Main => None,
            Layer::Drawer => Some(self.drawer_scroll.clone()),
            Layer::Popup => Some(self.modal_scroll.clone()),
        };
        canvas(
            move |bounds, window, _| {
                if !focus.is_focused(window) || !pending.replace(false) {
                    return;
                }
                let scroll = overlay_scroll.as_ref().unwrap_or_else(|| {
                    if databank_nav && window.viewport_size().width > px(760.) {
                        &nav_scroll
                    } else {
                        &scroll
                    }
                });
                let viewport = scroll.bounds();
                let gap = px(6.);
                let dy = if bounds.top() < viewport.top() + gap {
                    viewport.top() + gap - bounds.top()
                } else if bounds.bottom() > viewport.bottom() - gap {
                    viewport.bottom() - gap - bounds.bottom()
                } else {
                    return;
                };
                let scroll = scroll.clone();
                window.on_next_frame(move |window, _| {
                    let mut offset = scroll.offset();
                    offset.y = (offset.y + dy).clamp(-scroll.max_offset().y, px(0.));
                    scroll.set_offset(offset);
                    window.refresh();
                });
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    fn active_layer(&self) -> Layer {
        if self.popup.is_some() {
            Layer::Popup
        } else if self.drawer.is_some() {
            Layer::Drawer
        } else {
            Layer::Main
        }
    }
}
