use horizon_gpui_operations::{Config, PortalArt, open};

fn main() -> Result<(), String> {
    let names = [
        "HORIZON_GPUI_HOST",
        "HORIZON_GPUI_DATABASE",
        "HORIZON_GPUI_TOKEN",
    ];
    let config = match names.map(|name| std::env::var(name).ok()) {
        [None, None, None] => None,
        [Some(host), Some(database), Some(token)] => Some(Config::new(&host, &database, &token)?),
        _ => {
            return Err(
                "Set all three HORIZON_GPUI connection values or leave them unset to use samples."
                    .into(),
            );
        }
    };
    let trace = std::env::args().any(|arg| arg == "--trace");
    gpui_platform::application()
        .with_assets(PortalArt)
        .run(move |cx| open(cx, config, trace));
    Ok(())
}
