#[cfg(target_arch = "wasm32")]
use std::{cell::Cell, fmt::Write, rc::Rc};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Element, Event, EventTarget, FocusOptions, HtmlElement, KeyboardEvent, MediaQueryListEvent,
};

#[cfg(any(test, target_arch = "wasm32"))]
mod calendar;
#[cfg(target_arch = "wasm32")]
mod live_operations;
#[cfg(target_arch = "wasm32")]
mod operations;
#[cfg(target_arch = "wasm32")]
mod sample_data;

#[cfg(target_arch = "wasm32")]
const NAV_ITEMS: [(&str, &str); 8] = [
    ("Arrival", "arrival"),
    ("Operations", "operations"),
    ("Squadrons", "squadrons"),
    ("Databank", "databank"),
    ("Members", "members"),
    ("Merchandise", "merchandise"),
    ("Op Archive", "archive"),
    ("Admin", "admin"),
];

#[cfg(target_arch = "wasm32")]
fn navigation() -> String {
    let mut html = String::new();
    for (index, (label, icon)) in NAV_ITEMS.into_iter().enumerate() {
        if index == 6 {
            html.push_str(r#"<li class="nav-divider" aria-hidden="true"></li>"#);
        }
        html.push_str("<li>");
        let available = index < 2;
        if available {
            let _ = write!(html, r##"<a class="nav-item" href="#{icon}">"##);
        } else {
            let _ = write!(
                html,
                r#"<button class="nav-item" type="button" disabled title="{label} is not available in this preview">"#
            );
        }
        let _ = write!(
            html,
            r#"<img src="./art/{icon}.webp" alt=""><span>{label}</span>"#
        );
        html.push_str(if available {
            "</a></li>"
        } else {
            "</button></li>"
        });
    }
    html
}

#[cfg(target_arch = "wasm32")]
fn set_sidebar(root: &Element, toggle: &Element, expanded: bool) {
    let label = if expanded {
        "Collapse navigation"
    } else {
        "Expand navigation"
    };
    // All attribute names and values are fixed strings.
    let _ = root.set_attribute("data-nav", if expanded { "expanded" } else { "collapsed" });
    let _ = toggle.set_attribute("aria-expanded", if expanded { "true" } else { "false" });
    let _ = toggle.set_attribute("aria-label", label);
    let _ = toggle.set_attribute("title", label);
}

#[cfg(target_arch = "wasm32")]
fn sidebar_expanded(toggle: &Element) -> bool {
    toggle.get_attribute("aria-expanded").as_deref() == Some("true")
}

#[cfg(target_arch = "wasm32")]
fn focus_without_scroll(element: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

#[cfg(target_arch = "wasm32")]
fn listen(
    target: &EventTarget,
    event: &str,
    callback: impl FnMut(Event) + 'static,
) -> Result<(), JsValue> {
    let listener = Closure::<dyn FnMut(Event)>::new(callback);
    target.add_event_listener_with_callback(event, listener.as_ref().unchecked_ref())?;
    listener.forget(); // The portal stays mounted until the document is unloaded.
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn open_account_menu(root: &Element) -> Option<Element> {
    root.query_selector(".account-tools details[open]")
        .ok()
        .flatten()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("Browser window missing")?;
    let document = window.document().ok_or("Browser document missing")?;
    let root = document
        .get_element_by_id("portal")
        .ok_or("Portal root missing")?;
    // Only checked-in markup and the fixed NAV_ITEMS labels go through this path.
    root.set_inner_html(
        &include_str!("shell.html")
            .replace("{{navigation}}", &navigation())
            .replace("{{operations}}", include_str!("operations.html")),
    );
    operations::mount(&window, &document, &root)?;
    let toggle = document
        .get_element_by_id("nav-toggle")
        .ok_or("Navigation toggle missing")?;
    let compact = window
        .match_media("(max-width: 760px)")?
        .ok_or("Media query unavailable")?;
    set_sidebar(&root, &toggle, !compact.matches());

    // The compact rail overlays the content; desktop expansion is a layout choice.
    listen(&document, "click", {
        let (root, toggle, compact) = (root.clone(), toggle.clone(), compact.clone());
        move |event| {
            let Some(target) = event
                .target()
                .and_then(|node| node.dyn_into::<Element>().ok())
            else {
                return;
            };
            if let Some(menu) = open_account_menu(&root)
                && !menu.contains(Some(&target))
            {
                let _ = menu.remove_attribute("open");
            }
            if compact.matches()
                && sidebar_expanded(&toggle)
                && (!matches!(target.closest(".sidebar"), Ok(Some(_)))
                    || matches!(target.closest(".sidebar nav a"), Ok(Some(_))))
            {
                set_sidebar(&root, &toggle, false);
            }
        }
    })?;
    listen(&document, "keydown", {
        let (root, toggle, compact) = (root.clone(), toggle.clone(), compact.clone());
        move |event| {
            if !event
                .dyn_ref::<KeyboardEvent>()
                .is_some_and(|event| event.key() == "Escape")
                || matches!(root.query_selector("dialog[open]"), Ok(Some(_)))
            {
                return;
            }
            if let Some(menu) = open_account_menu(&root) {
                let _ = menu.remove_attribute("open");
                if let Ok(Some(summary)) = menu.query_selector("summary")
                    && let Some(summary) = summary.dyn_ref::<HtmlElement>()
                {
                    focus_without_scroll(summary);
                }
                event.prevent_default();
            } else if compact.matches() && sidebar_expanded(&toggle) {
                set_sidebar(&root, &toggle, false);
                if let Some(toggle) = toggle.dyn_ref::<HtmlElement>() {
                    focus_without_scroll(toggle);
                }
                event.prevent_default();
            }
        }
    })?;

    let manually_toggled = Rc::new(Cell::new(false));
    let click = {
        let (root, toggle, manually_toggled) =
            (root.clone(), toggle.clone(), manually_toggled.clone());
        Closure::<dyn FnMut()>::new(move || {
            manually_toggled.set(true);
            set_sidebar(&root, &toggle, !sidebar_expanded(&toggle));
        })
    };
    toggle.add_event_listener_with_callback("click", click.as_ref().unchecked_ref())?;
    let resize =
        Closure::<dyn FnMut(MediaQueryListEvent)>::new(move |event: MediaQueryListEvent| {
            if !manually_toggled.get() {
                set_sidebar(&root, &toggle, !event.matches());
            }
        });
    compact.add_event_listener_with_callback("change", resize.as_ref().unchecked_ref())?;
    // The two listeners live for the lifetime of this single-screen preview.
    click.forget();
    resize.forget();
    Ok(())
}
