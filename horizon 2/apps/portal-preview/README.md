# Arrival Platform preview

A standalone Horizon 2 Rust/WASM experiment for the two 1920 × 1080 boards in `Empty page.penpot`. Both boards use the same sidebar and masthead markup. The Rust toggle controls the sidebar state; CSS handles the layout, including a closed-by-default sidebar on narrow screens.

The backdrop (including its decorative telemetry), wordmark, navigation icons, emblem, and example avatar in `static/art/` are individual assets from the supplied Penpot export. The layout, controls, and framing are HTML/CSS/SVG, not a rendered image of the board. All preview UI text uses [Inter](static/art/inter-OFL.txt), bundled locally under the OFL. No Penpot compiler is needed.

Arrival and Operations are implemented. Operations uses the supplied Overview, Expanded, and Creator boards as references. You can filter by branch or signup, search, view an operation, sign up with zero or more role preferences, sign off, and preview or publish a new operation into the sample list. The creator adds and removes named role chips, and a signup occupies one place regardless of how many roles were selected.

Sample Operations state is shared across the three views but lives in the current browser tab only. A page reload resets it. The creator's personal-ships toggle enables an optional sample hangar selection, and the organisation fields use a sample directory. Neither confers real access or verifies ownership. Published samples can export a UTC calendar event; only built-in sample operations have links that survive reload. Rank restrictions, templates, and Discord announcements are visibly disabled. The inbox and profile also use example data.

On larger viewports, the preview scales the whole 1920 × 1080 design proportionally. The shorter axis limits the scale, so ultrawide screens keep their extra side space rather than stretching controls or cropping the workspace. Smaller viewports keep the existing responsive layouts.

## Run locally

From `horizon 2/`, use the workspace Rust toolchain, Node, the matching `wasm-bindgen` CLI, and Python 3 (or another static HTTP server):

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
npm run portal:build
python -m http.server 5182 --bind 127.0.0.1 --directory apps/portal-preview/build
```

Open `http://127.0.0.1:5182/` or go directly to `http://127.0.0.1:5182/#operations`. If the CLI is not on `PATH`, set `WASM_BINDGEN` to the path to its executable before building. The build output is ignored by Git.

## Connect live Operations

1. On **Operations**, choose **Connect live**. Enter the origin of a trusted SpaceTimeDB instance (HTTPS, or HTTP on loopback), a database with the current Horizon 2 module, and a short-lived token for a verified Horizon account with Operations access. The database's HTTP and WebSocket endpoints must be reachable from the browser.
2. Open the portal in a second window and connect to the same database with a different member account. Open the same published operation in both windows. Sign up with several role preferences in one window; both should see the player count change, but only the signing-up account sees its preferences. Sign off to release the seat.
3. Disconnect one window's network while leaving the other online. Change a signup in the connected window, then restore the network. The first window should re-subscribe and show the current count without a reload. During reconnect, the portal hides live rows and does not replay writes.

The Rust browser SDK and generated bindings subscribe to `visible_operations` and call the existing signup and leave reducers. There is no separate live roster in the portal. SpaceTimeDB 2.18 manages reconnect and replays the subscription. The portal becomes ready only after the refreshed subscription is applied; if a signup response was lost, check the refreshed signup before retrying. A live operation link can be reopened after connecting to the same database. **Connection settings → Use samples** stops the live connection (including pending reconnects) and returns to the tab-local preview.

This is a developer connection, not a Citizen iD sign-in screen. The token is held in memory for the connection and retries, not written to browser storage or placed in a link. Live creation, ship selection, and the full roster are not connected. The Svelte sign-in proof, Tauri packaging, backend module, and Horizon 1 are unchanged.
