# Horizon GPUI portal preview

A shared Rust/GPUI recreation of the [Arrival Platform DOM preview](../portal-preview/README.md).
Windows and browser WASM render the same views. The browser HTML only starts
GPUI; it does not implement a second portal.

- **Arrival:** Penpot scene and artwork, collapsible navigation rail, masthead,
  and sample inbox/profile menus.
- **Navigation:** Sections settle into place with a short slide, without
  fading their colors. The sidebar and masthead stay visible, and the web
  preview skips the slide when the browser requests reduced motion.
- **Selecting and copying (web):** Right-click opens your normal browser
  menu. Canvas text isn't directly selectable like HTML: choose **Select
  text** on a Databank article or an expanded operation to highlight and copy
  any excerpt in a read-only browser dialog.
- **Operations:** Upcoming/Joined, title search, branch filter, operation
  details in an accordion, participant counts, role preferences, signup and
  sign-off, copy link, and UTC calendar export. **View operation** opens the
  briefing and roster inside that card without leaving the list; opening
  another operation closes the first. The details slide in and out in place.
  The main sidebar animates between its icon rail and expanded navigation;
  on narrow screens it opens over the page. The web preview respects the
  browser's reduced-motion setting for both transitions.
- **Databank:** The Penpot reading layout with searchable Organization and
  Branches navigation. Standalone articles sit alongside topics. Topics
  open as pages and have a separate disclosure control for nested entries.
  The content in this preview is sample data, including when Operations
  is connected to a live database.
- **Article Studio:** In sample mode, open an article or topic and choose
  **Edit article**. The Horizon toolbar uses the shared CrabTime writing
  surface for headings, lists, quotes, code, inline formatting, links, and
  undo/redo. **Preview** shows the formatted result without updating the
  reader; **Save article** updates the reader, navigation title, and search
  in the current app session.
- **Creator and editor:** **Create operation** and **Edit operation** open a
  right-side drawer over the Operations list in sample mode. The form scrolls
  independently, with Preview and Publish/Save always visible. Preview stays
  in the drawer. Escape, the close button, or the shaded backdrop closes it
  without saving. Sample changes reset on restart or reload.
- **Live Operations:** Enter a member token in the GPUI connection dialog.
  Live reads and signup/sign-off use Horizon's generated Rust bindings and
  existing SpaceTimeDB 2.18 views/reducers. Actions pause during reconnect
  until subscriptions are applied again. Unconfirmed writes are not replayed.

The preview samples, calendar formatter, and source artwork are reused from
the DOM preview. The GPUI views paint frames and lay out text and controls;
they are not flattened Penpot boards. The GPUI application keeps a separate
Rust 1.100.1 / GPUI 0.3.0 / wasm-bindgen 0.2.130 toolchain. Bundled Inter
4.1 static faces come from the [Inter release](https://github.com/rsms/inter/releases/tag/v4.1)
and carry the [SIL Open Font License](Inter-LICENSE.txt).

## Run both targets

From `horizon 2/apps/gpui-operations`:

```powershell
# Windows MSVC build tools and a Windows SDK with fxc.exe are required.
# Set GPUI_FXC_PATH if the Windows SDK shader compiler is not discovered.
cargo run --locked --bin horizon-gpui-desktop

# Browser: install wasm-bindgen-cli 0.2.130, or pass its path via -WasmBindgen.
./build-web.ps1
py -m http.server 5183 --bind 127.0.0.1 --directory build
```

Run Cargo from this directory so it picks up `.cargo/config.toml`. Both GPUI
builds use `horizon 2/target/gpui` by default, not a separate `target` in this
app. The Windows development executable is at
`../../target/gpui/debug/horizon-gpui-desktop.exe`. The browser server still
serves this app's `build/` directory. If you set `CARGO_TARGET_DIR`, the browser
build uses the same override as Cargo.

Open `http://127.0.0.1:5183/`, or start at `/#operations`. Samples need no
database or token. The browser needs WebGPU or WebGL2. A built-in sample link
opens its card in the list after reload; a live link requires reconnecting to
the same database. On Windows, **Copy link** generates the corresponding
loopback browser-preview URL.

Open `/#databank` for the Databank. Within **Horizon Interstellar**,
**Introduction to Horizon** is a direct entry; **Discord Code of Conduct**
is a topic with **Members** beneath it. The nested page has its own URL:
`/#databank/horizon-interstellar/discord-code-of-conduct/members`. Opening
it directly reveals the whole branch. Search matches article titles and
body text while retaining the matching result's parent pages. On narrow
screens, **Browse Databank** opens the tree without pushing an opened
article below the navigation by default.

To test live, use **Operations → Connect live** with a trusted HTTPS or
loopback HTTP origin, a database running the current Horizon module, and a
short-lived member token. Use a disposable database for test writes. Windows
can also start directly in live mode when `HORIZON_GPUI_HOST`,
`HORIZON_GPUI_DATABASE`, and `HORIZON_GPUI_TOKEN` are all set in the launch
environment. No credential is stored by the app or added to a link.

## Verification checklist

1. Open Arrival and Operations; compare the rail, masthead, overview, expanded
   operation, and Creator with the original DOM preview at the same size.
   Check a narrow window and a viewport larger than 1920 × 1080.
2. Search for a title, change branch and Joined filters, open the Idris Brawl
   sample, pick roles and a sample ship, and sign off. The preferences occupy
   one seat. Download and inspect the `.ics` file.
3. Create a sample: pick a date from the calendar, then choose the UTC hour
   and one of `:00`, `:15`, `:30`, or `:45`. Add roles, preview, go back, and
   publish. Confirm the selections survive the trip back from preview and the
   published sample resets on reload.
4. Connect Windows and Chrome with separate fixture members on a disposable
   database. Sign up, check the peer count, drop and restore Chrome's socket,
   then choose **Use samples** in **Connection settings**.
5. In Databank, open **Discord Code of Conduct**, collapse it without leaving
   the article, reopen it, then open **Members**. Use Back and open the sibling
   **Introduction to Horizon**. Search for `filed under` to find **Members**
   by body text. At a narrow viewport, check that **Browse Databank** opens
   and hides the tree without changing the selected article.
6. Edit **Members** in sample mode. Change its title, format a paragraph, and
   preview it. Return to the article without saving and confirm the reader
   still shows the old version. Resume and save, then look up the new title
   in the same branch. Reload to confirm the sample content resets.

The Windows and WASM builds, both Clippy checks, and eight GPUI unit tests
passed. The Chrome smoke tests exercised sample signup and sign-off, Creator
preview/publish, calendar download, clipboard and history, and 390px and
2560px layouts. The Windows smoke test exercised the rail, inbox, signup and
sign-off, and opening the Creator. The live smoke test used a disposable
SpaceTimeDB with fixture members: Chrome's signup updated the Windows count,
and reconnect picked up a signup made while Chrome was offline.

## Differences and limits

- The screens use the same art, design dimensions, and viewport scaling rule,
  but are not pixel-identical. Date and time are selection-only GPUI pickers
  on both platforms; times are UTC. Other dropdown choices open in GPUI dialogs,
  and bounded numbers use text fields. The browser has canvas scrolling rather
  than the DOM scrollbar.
- Real Citizen iD sign-in, live creation, the full live roster, and live ship
  ownership are out of scope, just as in the DOM preview. Rank gating,
  templates, Discord announcements, and the other navigation sections are
  placeholders. No existing frontend is replaced.
- The Databank preview does not import Horizon 1 content or read Horizon 2's
  private archive tables. Unsaved drafts survive navigation in the sample
  session, but both drafts and saved changes reset on reload. Live editing,
  publishing, collaboration, and importing images from a file are not wired
  up. The archive schema already has a versioned structured entry body for
  live authoring; Horizon owns publication, visibility, and placement.
- The editing engine is developed in CrabTime and consumed here as a
  [checked-in snapshot](vendor/crabtime/README.md) so build and CI do not
  depend on an attached CrabTime checkout.
- **Browser accessibility still blocks replacing the DOM preview.** GPUI's
  canvas does not expose its controls in Chrome's accessibility tree. GPUI
  focus handling and Windows accessibility metadata do not replace a browser
  accessibility bridge. Touch, IME behavior, and non-Chromium browsers have
  not been verified.
