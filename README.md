# RustyHand

A local desktop workbench for actually learning Rust instead of clicking through multiple-choice quizzes and pretending you understand lifetimes.

Built with Tauri, Svelte 5, and CodeMirror 6. Your code compiles and runs against real `cargo test` suites on your own machine, so when `rustc` and the borrow checker yell at you, it is the real thing.

## How it works

- **Three-pane layout:** Mission brief on the left, CodeMirror editor in the middle, docs and hints on the right. No tab juggling while trying to read a compiler error.
- **Real `cargo test` runner:** Runs asynchronously inside a persistent scratch crate at `~/.cache/rustyhand/runner/` so Cargo keeps its incremental build cache warm between runs.
- **Chapter gating:** Beat a chapter's capstone mission to unlock the next one.
- **Profiles:** Separate progress, code drafts, saved memory snapshots, and clipboard history per profile.
- **Zero-rebuild customization:** Missions, themes, and profiles live outside the binary. Drop in a new chapter or tweak CSS variables and hit reload instead of recompiling the whole app.

## Config directory

App data sits in `~/.config/rustyhand/` (or `$XDG_CONFIG_HOME/rustyhand/`):

```text
~/.config/rustyhand/
├── missions/        # Chapter folders with .mis files (TOML syntax)
├── themes/          # CSS themes (oxblood.css and espresso_dark.css auto-generate on first run)
└── profiles.json    # Profiles, progress, and drafts
```

### Adding chapters and themes

- **Chapters:** Click **+ Import Chapter** in the top bar and pick a `.zip` of `.mis` files (everything gets validated before touching disk), or drop `.mis` files straight into `missions/` and hit reload.
- **Themes:** Toss any `.css` file into `themes/`, hit reload, and switch to it from the theme dropdown.

## Requirements

- Rust toolchain (`cargo` via `rustup`) in `PATH`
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

*Arch Linux tax:* if AppImage bundling chokes on `strip`, run `NO_STRIP=1 cargo tauri build`.rgo tauri build`.ce.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).
