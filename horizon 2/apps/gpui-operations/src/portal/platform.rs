use gpui::{AsyncApp, Context, WindowHandle};

use super::{Portal, Route};

pub(super) fn initial_route() -> Route {
    #[cfg(target_arch = "wasm32")]
    if let Some(hash) = web_sys::window().and_then(|window| window.location().hash().ok()) {
        return Route::parse(&hash);
    }
    Route::Arrival
}

pub(super) fn listen_for_history(_window: WindowHandle<Portal>, _cx: AsyncApp) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};
        let Some(browser) = web_sys::window() else {
            return;
        };
        let mut cx = _cx;
        let listener = Closure::wrap(Box::new(move || {
            let route = initial_route();
            let _ = _window.update(&mut cx, |portal, window, cx| {
                if portal.route != route {
                    portal.navigate(route, window, cx);
                }
            });
        }) as Box<dyn FnMut()>);
        if browser
            .add_event_listener_with_callback("hashchange", listener.as_ref().unchecked_ref())
            .is_ok()
        {
            // The browser has one portal window, with the same lifetime as the page.
            listener.forget();
        }
    }
}

pub(super) fn write_hash(_route: Route) {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        let hash = _route.hash();
        if window.location().hash().ok().as_deref() != Some(&hash) {
            let _ = window.location().set_hash(&hash);
        }
    }
}

pub(super) fn reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(query) = web_sys::window().and_then(|window| {
        window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
    }) {
        return query.matches();
    }
    false
}

pub(super) fn select_text(_text: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;

        let elements = || {
            let document = web_sys::window()?.document()?;
            let dialog = document
                .get_element_by_id("select-text-dialog")?
                .dyn_into::<web_sys::HtmlDialogElement>()
                .ok()?;
            let field = document
                .get_element_by_id("select-text-content")?
                .dyn_into::<web_sys::HtmlTextAreaElement>()
                .ok()?;
            Some((dialog, field))
        };
        if let Some((dialog, field)) = elements() {
            field.set_value(_text);
            if dialog.show_modal().is_ok() {
                field.set_selection_range(0, 0).ok();
                field.set_scroll_top(0);
                return true;
            }
            field.set_value("");
        }
    }
    false
}

pub(super) fn clear_creator_hash(_route: Route) {
    #[cfg(target_arch = "wasm32")]
    if initial_route().opens_creator()
        && let Some(window) = web_sys::window()
        && let Ok(history) = window.history()
    {
        let _ =
            history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&_route.hash()));
    }
}

pub(super) fn link(route: Route) -> String {
    #[cfg(target_arch = "wasm32")]
    if let Some(location) = web_sys::window().and_then(|window| window.location().href().ok()) {
        let root = location.split('#').next().unwrap_or(&location);
        return format!("{root}{}", route.hash());
    }
    format!("http://127.0.0.1:5183/{}", route.hash())
}

pub(super) fn save_calendar(id: u64, event: String, cx: &mut Context<Portal>) {
    let name = format!("horizon-operation-{id}.ics");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let directory = std::env::current_dir().unwrap_or_default();
        let destination = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn(async move |portal, cx| {
            let notice = match destination.await {
                Ok(Ok(Some(path))) => match std::fs::write(path, event) {
                    Ok(()) => "Calendar event saved.",
                    Err(_) => "Could not save the calendar event.",
                },
                Ok(Ok(None)) => return,
                _ => "Could not open the calendar save dialog.",
            };
            let _ = portal.update(cx, |portal, cx| {
                portal.notice = notice.into();
                cx.notify();
            });
        })
        .detach();
    }
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let download = || {
            let document = web_sys::window()?.document()?;
            let element = document
                .create_element("a")
                .ok()?
                .dyn_into::<web_sys::HtmlAnchorElement>()
                .ok()?;
            let encoded = url::form_urlencoded::byte_serialize(event.as_bytes())
                .collect::<String>()
                .replace('+', "%20");
            element.set_href(&format!("data:text/calendar;charset=utf-8,{encoded}"));
            element.set_download(&name);
            element.click();
            Some(())
        };
        if download().is_none() {
            log("Could not create the calendar download.");
        }
        cx.notify();
    }
}

pub(super) fn log(message: &str) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&format!("horizon-gpui {message}").into());
    #[cfg(not(target_arch = "wasm32"))]
    println!("horizon-gpui {message}");
}
