<div align="center">

```
⚡ GITPULSE ⚡
```

### *Your Git repository — alive.*

A real-time ASCII visualization engine for Git.
Watch commits **rain**, branches **grow**, merges **lightning-strike**, and conflicts **storm** — all inside your terminal.

[![Crates.io](https://img.shields.io/crates/v/gitpulse?style=flat-square&color=00FF41&logo=rust)](https://crates.io/crates/gitpulse)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Stars](https://img.shields.io/github/stars/shariquetelco/gitpulse?style=flat-square&color=FFD700)](https://github.com/shariquetelco/gitpulse/stargazers)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org)

</div>

---

## What is gitpulse?

**gitpulse** connects to any Git repository and transforms it into a **living terminal ecosystem**.

| Git Event | Visual |
|-----------|--------|
| Commits | 🌧 Falling neon particles |
| Branches | 🌳 Growing ASCII trees |
| Merges | ⚡ Lightning bolts |
| Conflicts | ⛈ Red storm particles |
| High activity | ☀ Bright animated day mode |
| Low activity | ☽ Calm dark night mode |

It's the heartbeat of your codebase — rendered in glorious terminal color.
Run it on a **big office monitor**, a **hackathon screen**, or your own terminal and never look at a plain `git log` the same way again.

---

## Demo

```
⚡ GITPULSE  │  repo: myapp  branch: main  │  ☀ ACTIVE
commits: 1,842  merges: 74  branches: 12  contributors: 8  │  14 commits/hr
ACTIVITY ████████████████████████░░░░░░ 78%
══════════════════════════════════════════════════════════════════
╭─ BRANCHES ─────╮╔══════ ☀ LIVE ACTIVITY ══════╗╭─ CONTRIBUTORS ────╮
│  ├◉ main HEAD  ││  ·  |  ·    ◉    ·  ·  │    ││  ◉ alice      312 ││  │             ││ ╱──◉            ·  ⋮  ·  │    ││    ████████   ││  ├○ feature    ││    │  ·  :   |     ·  *  ·  │    ││  ◎ bob        198 ││  │             ││   ╲──○    |  ·  ⚡  |  ●  │    ││    ████████░  ││  └○ hotfix     ││      │   ⚡   ·  ⚡  |  ·  │    ││  ● carol      87  │
│                 ││ ╱─○           ·  |  ∙  *  │    ││    █████░░░░  ││  ◉ WATCHING   ││     ╲─○    ⚡    |  ·  ⚡  │    ││  ○ dave       45  │
╰─────────────────╯║      ◉    ·  |  |  ∙  ·  ║    ║╰───────────────────╯
                   ╚═══════════════════════════╝
╭─ RECENT COMMITS ────────────────────────────────────────────────────────────╮
│  ⇌ a4f92d1  Merge branch 'feature/auth' into main   alice   2m ago         │
│  ● 7bc34f2  feat: add OAuth provider support          alice   8m ago         │
│  ● 2de89a1  fix: resolve session token expiry         bob     12m ago        │
│  ● c91f30e  chore: update dependencies                carol   1h ago         │
│  ● 88ab712  docs: add API reference                   dave    2h ago         │
╰─────────────────────────────────────────────────────────────────────────────╯
 [q] quit  [r] refresh  [+/-] speed  speed: 1.0x  │  activity: 78%  │  github.com/shariquetelco/gitpulse
```

---

## Install

### One-line install (Cargo)

```bash
cargo install gitpulse
```

### Build from source

```bash
git clone https://github.com/shariquetelco/gitpulse.git
cd gitpulse
cargo build --release
./target/release/gitpulse
```

### Linux / macOS (pre-built binary)

Check the [Releases](https://github.com/shariquetelco/gitpulse/releases) page for pre-built binaries.

---

## Usage

```bash
# Run in current directory (auto-discovers .git)
gitpulse

# Run on a specific repo path
gitpulse --repo /path/to/your/repo

# Faster animation (25ms interval)
gitpulse --interval 25

# Slower, calmer animation
gitpulse --interval 100
```

### Keyboard Controls

| Key | Action |
|-----|--------|
| `q` / `Esc` | Quit |
| `r` | Force refresh git data |
| `+` / `=` | Speed up animation |
| `-` | Slow down animation |
| `Ctrl+C` | Exit |

---

## Visual Modes

gitpulse adapts to your repository's **energy level**:

| Mode | Trigger | Look |
|------|---------|------|
| **☀ Day / Active** | Any recent commits | Bright neon particles, fast rain, vivid colors |
| **☽ Night / Quiet** | No recent activity | Dark starfield, slow drift, deep blues |
| **⚡ Merge Storm** | High merge count | Lightning bolts across the canvas |
| **⛈ Conflict Alert** | Merge conflicts exist | Red storm particles, warning badge |

---

## Color Language

gitpulse uses a deliberate, git-inspired color palette:

| Color | Meaning |
|-------|---------|
| 🟢 **Neon Green** | Commits, active branches, alive code |
| 🟡 **Gold** | Commit messages, high activity |
| 🔵 **Bright Blue** | Branches, remote tracking |
| 🩵 **Cyan** | Merges, integrations |
| 🔴 **Red** | Conflicts, errors |
| 🟠 **Orange** | Embers, energy |
| ⚪ **White/Blue** | Stars, quiet mode |

---

## Architecture

```
gitpulse/
├── src/
│   ├── main.rs         # CLI entry point, terminal setup, event loop
│   ├── app.rs          # Application state, tick loop
│   ├── git_engine.rs   # Git data reader (git2 crate)
│   ├── animation.rs    # Particle system, lightning, storm engine
│   ├── theme.rs        # Color palette & style definitions
│   └── ui.rs           # ratatui layout and rendering
├── Cargo.toml
└── README.md
```

**Tech stack:**
- [Rust](https://www.rust-lang.org) — Zero-cost, blazing-fast
- [ratatui](https://ratatui.rs) — Terminal UI framework
- [git2](https://crates.io/crates/git2) — Native libgit2 bindings
- [crossterm](https://crates.io/crates/crossterm) — Cross-platform terminal control
- [rand](https://crates.io/crates/rand) — Particle simulation randomness

---

## Why gitpulse?

Every developer works with Git every day.
But the activity inside that repo is **invisible** — buried in `git log` text.

gitpulse makes it **visible, beautiful, and alive**.

- Run it on a monitor at your **hackathon** or **startup office**
- Use it as a **live dashboard** at conferences and dev events
- Show your **team's momentum** in a way `git log --oneline` never could
- It's simply beautiful to watch

---

## Roadmap

- [ ] GitHub API mode — visualize any public repo remotely
- [ ] Multi-repo split-screen
- [ ] Sound effects (optional terminal bell rhythms)
- [ ] Export animation frames as SVG/GIF
- [ ] Configurable themes (cyberpunk, ocean, fire)
- [ ] Commit author avatars via gravatar
- [ ] Branch diff heatmap overlay

---

## Contributing

PRs welcome! gitpulse is proudly open source.

```bash
git clone https://github.com/shariquetelco/gitpulse.git
cd gitpulse
cargo run           # development run (uses current repo)
cargo test          # run tests
cargo clippy        # lint
```

Please open an issue before large changes. Code style: `cargo fmt`.

---

## License

MIT — free to use, fork, and modify. See [LICENSE](LICENSE).

---

<div align="center">

**If gitpulse made your terminal beautiful, please leave a ⭐**

Made with ❤️ and Rust by [@shariquetelco](https://github.com/shariquetelco)

</div>
