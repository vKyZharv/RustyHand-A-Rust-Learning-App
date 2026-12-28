# RustyHand

![RustyBanner](static/banner.png)

A local desktop workbench for actually learning Rust instead of clicking through multiple-choice quizzes and pretending you understand lifetimes.

Built with Tauri, Svelte 5, and CodeMirror 6. Your code compiles and runs against real `cargo test` suites on your own machine, so when `rustc` and the borrow checker yell at you, it is the real thing.

## How it works

- **Three-pane layout:** Mission brief and checklist on the left, CodeMirror 6 editor and output in the middle, Concept Docs (Overview, Why, How, Under the Hood) and the Companion panel on the right.
- **Built-in 10-chapter track (40 missions):** Runs from basics, ownership, and error handling through collections, generics, traits, lifetimes, iterators, smart pointers, trait objects, and concurrency—written with mental bridges for devs coming from Python or JavaScript.
- **Real `cargo test` runner with live diagnostics:** Compiles asynchronously inside a persistent scratch crate at `~/.cache/rustyhand/runner/` (or `%LOCALAPPDATA%\rustyhand\runner\` on Windows) with `--message-format=json`, surfacing inline error squigglies in the editor and plain-English error translations in the Companion panel.
- **IDE ergonomics without `rust-analyzer` bloat:** Lightweight Rust autocomplete and snippets (`match`, `if let`, `let else`, `impl`, std types), one-click `rustfmt` (`Shift+Alt+F`), 4-space tab indentation, bracket closing, and a live diff gutter tracking edits against starter code.
- **Chapter gating:** Beat a chapter's capstone mission to unlock the next one.
- **Profiles & onboarding:** First launch opens a welcome screen to create a profile and pick a theme. Each profile tracks its own XP, completed missions, hash-versioned code drafts, saved memory snapshots, and clipboard history.
- **Zero-rebuild customization:** Missions and CSS themes live outside the binary. Drop in new chapters or tweak theme variables and hit reload instead of recompiling.

## Default themes

Eight external CSS themes auto-generate on first run, including dark, light, and hybrid options with theme-aware syntax highlighting:

- `midnight_sapphire.css`
- `french_wine_dark.css`
- `french_wine_light.css`
- `porcelain_obsidian.css`
- `espresso_dark.css`
- `gruvbox_dark.css`
- `tokyo_night.css`
- `everforest_dark.css`

## Config directory

App data sits in `~/.config/rustyhand/` (or `$XDG_CONFIG_HOME/rustyhand/` on Linux, `%APPDATA%\rustyhand\` on Windows):

```text
~/.config/rustyhand/
├── missions/        # Chapter folders with .mis files (TOML syntax)
└── themes/          # External CSS themes
```

### Adding chapters and themes

- **Chapters:** Click **+ Import Chapter** in the top bar and pick a `.zip` of `.mis` files (validated before touching disk), or drop `.mis` files straight into `missions/` and hit reload.
- **Themes:** Toss any `.css` file into `themes/`, hit reload, and switch to it from the theme dropdown.

## Requirements

- Rust toolchain (`cargo` and `rustfmt` via `rustup`) in `PATH`
- Node.js and npm (for building from source)

## Dev & release builds

Dev mode:

```bash
npm install
cargo tauri dev
```

Release build:

```bash
npm run check && npm run build
cargo tauri build
```

*Linux / Arch tax:*
- If AppImage bundling chokes on `strip`, run `NO_STRIP=1 cargo tauri build`.
- If WebKitGTK glitches or drops tiles on Wayland/NVIDIA, launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1`.=1 cargo tauri build`.rgo tauri build`.ce.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).
