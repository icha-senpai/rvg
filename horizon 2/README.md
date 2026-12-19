# Horizon 2

Horizon 2 is the separate Horizon Interstellar rebuild. The [foundation specification](docs/architecture/foundation-design-spec.md) describes the architecture, and Horizon 1 remains the behavioral reference in the parent repository.

The [Operations behavior map](docs/domains/operations-behavior-map.md) records Horizon 1 behavior and documents the [implemented Horizon 2 workflows](docs/domains/operations-behavior-map.md#horizon-2-first-backend-slice), including intentional differences.

The [squadron membership workflow](docs/domains/squadron-membership.md) describes applications, approvals, removal, and their effect on Operations access.

The [Horizon 1 schema migration map](docs/domains/horizon-1-schema-map.md) tracks which Laravel tables are replaced, ported, deferred, or retired. A schema port does not import existing rows.

The [Citizen iD research notes](docs/domains/citizenid-identity-research.md) record the OAuth/OIDC, RSI and Discord claim constraints that informed the staging sign-in proof.

The [SpaceTimeDB release map](docs/architecture/spacetimedb-release-map.md) tracks changes from June 2026 through 2.18; the [Horizon field guide](docs/architecture/spacetimedb-field-guide.md) explains what to apply, test, or defer.

## Current implementation

- `apps/web`: Client-only Svelte 5 and SvelteKit app with TypeScript, Vite, the static adapter, and vanilla CSS. The current UI is a Citizen iD staging sign-in and account view with SpaceTimeDB connection recovery. It does not yet expose the Operations or access-management workflows. TipTap core, ProseMirror, and StarterKit are installed for a future editor wrapper.
- `apps/portal-preview`: Separate Rust/WASM experiment for the Penpot Arrival Platform and Operations designs. The list, details, signup and sign-off can connect to SpaceTimeDB with a member token; the Creator and ship picker are sample-only. It does not replace `apps/web` or implement Citizen iD sign-in. See [preview setup](apps/portal-preview/README.md).
- `apps/gpui-operations`: Shared [GPUI portal preview](apps/gpui-operations/README.md) for Windows and browser WASM, recreating Arrival and the Operations overview, details, signup, and sample Creator. It uses the existing SpaceTimeDB signup contract and does not replace either frontend.
- `services/spacetime`: Rust SpaceTimeDB 2.19.0 module. Citizen iD sync does not grant Horizon roles. The database owner explicitly bootstraps access; reducers enforce role grants, scoped permissions, and command assignments. The Operations backend implements drafts, publication, signup changes, lifecycle transitions, live rosters, voice layouts, after-action review, statistics, and settlement drafts. Settlement drafts do not post payouts, and the voice layout does not provision Discord channels. Other domains, including promotions, media, ledger transfers, UEX, and Archive, still have storage without end-to-end workflows.
- `services/edge`: Same-origin token exchange bridge for Citizen iD staging sign-in. Vite proxies `/auth/token` to it; a static deployment needs an equivalent reverse-proxy route.
- `services/discord`: Rust executable with Twilight Gateway/HTTP/model, Tokio, tracing, and the SpaceTimeDB SDK. It compiles the generated Rust bindings; running it currently only reports that the scaffold is ready.
- `apps/desktop`: Tauri 2 shell using the same built Svelte UI.
- `packages/generated`: generated TypeScript and Rust SpaceTimeDB bindings. Never edit these by hand.
- `tooling`: project-pinned SpaceTimeDB CLI wrapper and binding generation.
- ESLint, Prettier, Svelte checks, Rustfmt, Clippy, and Playwright with Chromium.

Dependencies are locked in `package-lock.json` and `Cargo.lock`. Rust is pinned by `rust-toolchain.toml`. Use Node 24.22.1 or later on the 24.x line and npm 11 or newer.

## Setup

Run these commands from this folder:

```powershell
npm ci
spacetime version install 2.19.0
npm run bindings
npm exec -- playwright install chromium
```

Horizon 2 targets SpaceTimeDB 2.19.0 for the runtime, Rust module, Rust and web SDKs, and both binding generators. On Windows, the CLI wrapper selects the installed version directly without changing other projects' global SpaceTimeDB version. Set `HORIZON_SPACETIME_CLI` to override the executable; otherwise the wrapper falls back to checking `spacetime` on PATH. Installing the CLI and generating bindings does not upgrade an existing database.

## Connection recovery

After an established database connection drops, the browser SDK retries using the current valid Citizen iD credential and replays its existing subscriptions. The account card remains visible with a reconnecting notice; live actions stay unavailable until the account subscription finishes resynchronizing. Resume events do not create a competing connection, and requests are not automatically repeated by the application. Failed first connections and terminal failures retain the explicit Retry connection control.

Cached account data does not extend a sign-in: token expiry, sign-out, an identity change, or terminal authentication failure clears it. Sign-out also cancels pending reconnects. This behavior applies to the shared web client used by Tauri; it does not prevent browser or development-server reloads.

Windows desktop builds require Visual Studio C++ build tools and the WebView2 runtime. Both were present during initial setup.

## Development

```powershell
npm run dev
```

The dev server listens at `http://127.0.0.1:5173`. The initial route shows the Citizen iD staging UI; opening it locally does not replace the configured staging origin for sign-in. For the staging setup and verification commands, see [AGENTS.md](AGENTS.md#citizen-id-staging-identity-proof-verification-notes).

For Citizen iD testing at `https://horizon.ichaa.dev`, run
`npm run preview:staging`. It builds for the public staging origin and serves a
separate static output on `127.0.0.1:5273`, so ordinary local builds do not
replace files being served. Stop that preview before rebuilding staging.
The preview only proxies the SDK's token exchange and the Horizon subscription
to `127.0.0.1:3100`; it does not expose SQL or other databases. The sign-in bridge
still handles `/auth/token` on port `3102`. Use the public staging origin for
sign-in; the loopback URL is useful for checking that the frontend renders.

Desktop development starts the same web client:

```powershell
npm run desktop:dev
```

Do not separately start the web dev server on the same port when using this command. Production desktop compilation without an installer:

```powershell
npm run desktop:build -- --no-bundle
```

For the SpaceTimeDB module:

```powershell
npm run spacetime -- build --module-path services/spacetime
npm run bindings
```

No database is published during setup. Before starting a local database, check whether port 3000 already belongs to another project. Use `npm run spacetime -- start --help` to choose a dedicated listen address and data directory.

## Verification

```powershell
npm run check
npm run lint
npm run build
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --locked -p horizon-spacetime
cargo test -p horizon-discord -p horizon-desktop --all-targets
```

`npm run format` formats the web source. Regenerate bindings whenever the module schema or reducer signatures change. The native SpaceTimeDB `test-utils` harness runs the [Operations tests](services/spacetime/src/operations/tests.rs) and claims unit tests without a server. Keep the WASM build and host-level tests for publication, authentication, subscriptions, recovery, and concurrent requests. Playwright covers the [staging identity flow](apps/web/tests/citizen-id-auth.spec.ts); the [portal verification steps](apps/portal-preview/README.md#connect-live-operations) exercise live updates and reconnect in two windows.

## Local artifact cleanup

Automatic deployment backups and retained rollback copies are disabled by Boss's policy. Use Git for source history. Keep temporary verification files only until their checks finish, and retain transfer data only while an interrupted restoration still needs it.

From the parent `dev2` folder, run `powershell -NoProfile -ExecutionPolicy Bypass -File cleanup-local-artifacts.ps1` to preview known disposable files. Add `-Apply` to remove them without saving a cleanup report. The helper protects live `.runtime/citizenid-auth` data, credentials, current builds/bindings, dependencies, uploads, service logs and claims-harness source. It rejects linked or active paths. Only generated claims-test build output, duplicate old bindings, probes and browser reports are removed.

### Central Rust build cache on Windows

Set the Windows user environment variable `CARGO_BUILD_BUILD_DIR` to
`C:/Rust/build/{workspace-path-hash}` to put Cargo's intermediate files in one
place, partitioned by workspace or checkout. Reopen terminals and build tools
after changing it. This uses Cargo's `build.build-dir` setting, not
`CARGO_TARGET_DIR`: final executables and WASM stay at their existing paths.
Older Cargo versions without `build.build-dir` may ignore it. Store only
Cargo intermediate artifacts in `C:\Rust\build`, never database data.

From `horizon 2`, install the helper once if you want to run it from anywhere:

```powershell
Copy-Item -LiteralPath .\tooling\clean-rust-build-cache.ps1 -Destination C:\Rust\clean-build-cache.ps1
```

Run `C:\Rust\clean-build-cache.ps1` to preview, or
`C:\Rust\clean-build-cache.ps1 -OlderThanDays 7 -Apply` to remove older caches.
You can also run the project copy directly.

Omit `-OlderThanDays` to include every recognized cache. `-Apply` removes
only tagged Cargo caches in the dedicated directory and makes the next build
recompile those intermediates. It does not touch local `target` outputs,
Cargo's downloads, or Rust toolchains. Stop active builds before cleaning.
To go back to project-local build caches, remove the user environment variable.

## Next Integration Steps

The staging identity proof and Operations backend are not yet a complete product. These are still outstanding:

- Production Citizen iD registration and endpoints, the deployed `/auth/token` route, and desktop CSP updates for production endpoints. The desktop CSP permits only the local SpaceTimeDB endpoint.
- Penpot assets, design tokens, and UI primitives; wire the Operations and access-management screens to the existing reducers and views.
- Live Discord account mapping, gateway and interaction handling, and a worker for durable Discord jobs.
- Settlement finalization and payout posting, plus R2 configuration and signed uploads.
- PWA manifest, Horizon icons, shell caching, install testing, and push notifications. Browser connection recovery is already implemented.
- CI enforcement and generated-binding drift checks when CI is established.

Keep credentials out of committed files.
