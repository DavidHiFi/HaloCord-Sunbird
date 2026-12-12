# Contributing to HaloCord-Sunbird

Thanks for helping. Bug reports, ideas for plugins to bring across, and pull requests are all welcome.

If you use a coding agent, point it at [AGENTS.md](AGENTS.md). It holds the same workflow with every detail an agent needs.

## What this project is

HaloCord-Sunbird is a plugin repository for [Sunbird](https://github.com/sunbird-tools/sunbird), the mod for Discord Phoenix (Discord's own native desktop client). It holds every HaloCord plugin Sunbird lacks, plus enhanced versions of the ones it has. DavidHiFi is the main author.

There is no standalone client and there are no releases. Sunbird reads the repository through an index published on the `catalog` branch, and users add it once with **+ Repository** in the Plugin Catalog. [VISION.md](VISION.md) is the short version.

## Before you start

1. Read where the port stands: [docs/handoff/README.md](docs/handoff/README.md), then [still-missing.tsv](docs/handoff/still-missing.tsv) for what is left and [triage-2026-12-10.md](docs/handoff/triage-2026-12-10.md) for what each row needs.
2. Check what is already claimed: open pull requests, and the work in progress list in the handoff note. Do not start a plugin someone else is porting.
3. Check Sunbird's own catalog first. A plugin Sunbird already has is only ported when ours does more.
4. Pick one small thing, finish it, and say in your pull request which row or issue it closes.

## Set up from zero on Windows

1. Install [Git](https://git-scm.com).
2. Install Rust with [rustup](https://rustup.rs) and pick the MSVC toolchain when it asks. It needs the Visual Studio C++ build tools, which the installer offers to fetch. Then run `rustup default stable-x86_64-pc-windows-msvc`.
3. Install [Sunbird](https://sunbird.tools). Its launcher installs Discord Phoenix too. Sign in to Discord through it once.
4. Clone the repo: `git clone https://github.com/DavidHiFi/HaloCord-Sunbird` and open a terminal in it.
5. Install the plugin toolchain: `cd plugins`, then `rustup toolchain install`, then `cd ..`.
6. Build every plugin: `cargo hcs build`. The first run installs Sunbird's `plugin-pack` and downloads Binaryen's `wasm-opt` into `.tools/`. The plugins land in `dist/`.
7. Only for the Stream Deck keys: install [Node.js](https://nodejs.org) 24 or newer and the Stream Deck app 6.5 or newer.

On Linux the same steps work with the default `stable` toolchain. Sunbird's folder is `~/.local/share/discord-phoenix/sunbird` (`$XDG_DATA_HOME/discord-phoenix/sunbird` when that is set). On macOS it is `~/Library/Application Support/libdiscord/sunbird`. `LIBDISCORD_DATA_DIR` moves it on both.

## Build, test and install

| Command | What it does |
|---|---|
| `cargo hcs build` | Builds every plugin into `dist/`. Add `--dev` to keep panic messages, or plugin names to build only those. |
| `cargo hcs install` | Loads the built plugins into Sunbird, or copies them in for its next start. |
| `cargo hcs index` | Writes `dist/index.json`, the repository index Sunbird's catalog reads, with a hash per plugin. Name plugins to write a sample of just those. |
| `cargo hcs status` | Says whether Sunbird's developer shell is up. |
| `cargo hcs list` | Names the plugins the build will make. |
| `cargo test` | Tests the shared logic and the build tool. |
| `cargo clippy --all-targets` | Lints them. |
| `rustc --edition 2024 --test plugins/hc-<name>/src/logic.rs --crate-name hc_<name> --out-dir target/logic` | Builds one plugin's own logic tests; then run `target/logic/hc_<name>`. |
| `node --test streamdeck/test/` | Tests the Stream Deck keys against stand-in hosts. No Discord needed. |

## Making a change

1. Make a branch from `main` named `<type>/<short-name>`, where the type is `feat`, `fix`, `docs` or `chore`.
2. For a new plugin, copy the existing plugin closest to yours and follow "Adding a new plugin" in [AGENTS.md](AGENTS.md). Every `hc-*` folder is built, so there is no list to add it to.
3. Make every label, colour, size, time and on/off choice a setting with a plain title, a one-line description and a sensible default.
4. Put logic that needs no Discord in the plugin's `src/logic.rs` (or `crates/hcs-logic` when plugins share it), with tests.
5. Match the code around you: 3-space indent, lines up to 100 characters, comments only where the reason is not obvious.
6. Keep your branch rebased on `main` while the pull request is open.

## How to prove a plugin works

A clean build proves nothing about the plugin. Before you call it done:

1. `cargo test`, `cargo clippy --all-targets` and `cargo hcs build` pass, and the plugin's `logic.rs` tests pass.
2. `cargo hcs install hc-<name>` loads it in a real Sunbird, and it turns on under **User Settings > Sunbird Settings > Plugins**.
3. Use every menu row, command, decoration and setting it adds, and change each setting at least once.
4. Read its lines in Sunbird's Runtime Console and Phoenix's log, `discord-desktop.log` in `%LOCALAPPDATA%\DiscordPhoenix\logs`, and see no errors.
5. Take its row out of `docs/handoff/still-missing.tsv` in the same pull request, and say there what you used and what you saw.

Never send account-changing requests just to test something. Anything that changes a server is tried on a test server, and anything that acts on your account ships switched off and asks first.

## Pull request checklist

- [ ] One change per pull request.
- [ ] `cargo test` passes.
- [ ] `cargo clippy --all-targets` raises nothing new.
- [ ] `cargo hcs build` passes, and so does `cargo hcs index`.
- [ ] The `logic.rs` tests of each plugin you touched pass.
- [ ] `node --test streamdeck/test/` passes, if you touched `streamdeck/` or `hc-deck`.
- [ ] You loaded the plugin in a real Sunbird and used every row, command and setting it adds. Say how in the description.
- [ ] Every new choice is a setting with a title, description and default.
- [ ] A new plugin has `[package.metadata.hcs]` (section and blurb) in its `Cargo.toml`, and every user-facing change has a note in `changes/<branch-or-plugin>.md`.
- [ ] The blurb is one short plain sentence a non-coder gets, like `**Name:** Shows how long ago someone went offline.` No code words. End it with `Off at first.` when the plugin starts switched off.
- [ ] The diff leaves `README.md`'s plugin list, `CHANGELOG.md` and the `members` line in `plugins/Cargo.toml` alone. A job writes those after the merge, so pull requests never clash on them.
- [ ] No tokens, logs with tokens, Discord or Phoenix files, or personal paths in the diff.

## Commit style

- A short subject that says what changed, in plain words: `Voice Count: port HaloCord's VoiceCount to Sunbird`.
- A body only when the reason is not obvious from the change.
- No em dashes; commas, colons and parentheses read better.
- Small commits. Never commit build output (`dist/`, `target/`, `.tools/`).

## How reviews and merges happen

- The maintainer reviews every pull request. Expect questions or small change requests.
- A pull request merges only when every check passes, as a real merge commit, and its branch is deleted afterwards. `main` is never force-pushed.
- GitHub runs the same checks on every pull request (the `Checks` workflow). Run them locally first, paste what you ran, and wait for `Checks` to go green before asking for a merge. Clippy warnings fail the run.

## Automation you will see

A scheduled upkeep job runs twice a day. It watches Sunbird releases, the Discord Phoenix build Sunbird is tested with, the maintainer's Sunbird fork against upstream, the Sunbird version this repo builds against, open pull requests, issues and branches here and on the fork, new plugins in the Sunbird catalog, and the health of a real install.

On every push to `main` the `Catalog` workflow rebuilds every plugin and republishes the repository index. The weekly `Catalog health` workflow rebuilds against the newest Sunbird and opens an issue when a plugin stops building or the published index goes out of date.

For you this means:

- Commits that move the Sunbird pin can land on `main` at any time. Rebase on them.
- A pull request that conflicts with `main` waits until you rebase it.
- Your pull request is always reviewed by a person.

## Reporting a bug

[Open an issue](https://github.com/DavidHiFi/HaloCord-Sunbird/issues/new) and include:

1. What you did, what you expected, and what happened instead.
2. Your Sunbird version and Discord Phoenix build (both show in User Settings), and the plugin's version.
3. The plugin's lines from Sunbird's Runtime Console, or a screenshot.
4. If Discord crashed or a plugin would not load: Phoenix's log, `discord-desktop.log` in `%LOCALAPPDATA%\DiscordPhoenix\logs`. Read it first and cut anything that looks like a token.

Never attach anything that holds your Discord token or session: request headers, cookies, Sunbird's `debug-shell-token`, or anything from Discord's local storage or `store` folder. If a token ever ends up in an issue, change your Discord password at once, which signs every session out.

## Suggesting a feature

Open an issue that says what you want to do and why. If it is a HaloCord, Vencord or BetterDiscord plugin you miss, name it and link it. Check the [Sunbird catalog](https://sunbird.tools) first; plugins Sunbird already has are only ported when ours does more.

## Plans for the future

The full list, with what cannot come across and why, is in [docs/port-plan.md](docs/port-plan.md).

1. **The rest of HaloCord's plugins.** The remaining rows in `docs/handoff/still-missing.tsv`.
2. **Stereo voice in Voice & Video.** Stereo, bitrates up to 510 kbps, music mode, gain and encoder controls live in the maintainer's Sunbird fork, drawn inside Discord's own Voice & Video page.
3. **Stream Deck keys.** Mute, deafen, camera, screen share, push to talk, voice mode, leave, and the fake voice keys all work.
4. **Upstreaming to Sunbird.** Changes every Sunbird user would want go to [sunbird-tools/sunbird](https://github.com/sunbird-tools/sunbird) as pull requests.

## Code of conduct

Be kind and assume good intent. Harassment, slurs and personal attacks are not welcome here and get removed.

## License

HaloCord-Sunbird is released under the [EUPL-1.2](LICENSE), the same license as Sunbird. By contributing, you agree that your work is released under it too.
