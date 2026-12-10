# Agent rules for this repo

Read this before changing anything here. The owner's global rules still apply on top.

## This repo

- What it is: HaloCord's plugins and MochaCord look, rebuilt as Rust/wasm plugins for Sunbird (sunbird-tools/sunbird) on Discord's native Phoenix client. License EUPL-1.2, same as Sunbird.
- Layout: `plugins/hc-<name>/` one plugin crate each (own workspace, wasm, nightly from `plugins/rust-toolchain.toml`); `crates/hcs-logic/` shared pure logic with tests; `crates/hcs/` the `cargo hcs` tool. New plugin crates go in the `members` list of `plugins/Cargo.toml` (named, not a glob, so half-written folders and the script plugin `hc-deck` never break the build).
- Build: `cargo hcs build` (packs every plugin into `dist/`; fetches plugin-pack and wasm-opt into `.tools/` once).
- Check before every push: `cargo test`, `cargo clippy --all-targets`, `cargo hcs build`.
- Load into a running Sunbird: `cargo hcs install` (debug shell PUT when its token exists, else a copy into Sunbird's plugin folder for the next start).
- Release asset: the `dist/hc-*.wasm` files, attached one per plugin.
- Sunbird pin: the `rev` in `plugins/Cargo.toml` and `SUNBIRD_REV` in `crates/hcs/src/main.rs` move together, to a commit on Sunbird's main.
- Never commit Discord or Phoenix binaries, Sunbird's `debug-shell-token`, or anything from Discord's local storage.
- Every plugin setting has a plain title, a one-line description and a default. Plugin logic that needs no Discord goes in `hcs-logic` or a `logic.rs` with tests.
- The port plan is `docs/port-plan.md`: keep it in step when a plugin lands or a plan changes.

## How changes land

- Every job gets its own branch: `<type>/<short-name>` (`fix/`, `feat/`, `docs/`, `chore/`).
- Small commits with plain messages. Author `DavidHiFi <106938608+DavidHiFi@users.noreply.github.com>`. Agents go only in `Co-authored-by` lines.
- When the check passes, merge the branch into `main`, push, and delete the branch. No asking.
  If this repo says it takes pull requests, open one and merge it yourself once checks are green.
- Never force-push `main`. Never commit secrets, tokens, `.env` files or personal paths.
- At the end of a job, ask the owner once: "Cut a release?" If yes, bump the version, tag
  `vX.Y.Z`, build the asset, and publish the release with plain notes of what changed since
  the last one.
- Every release gets SHA-256 checksums and VirusTotal results by itself:
  `.github/workflows/release-scan.yml` runs when it is published and needs the `VT_API_KEY`
  repo secret (see the `github-repo-standard` skill). Check the run went green and the release
  notes show the "Checksums and VirusTotal" table. Run it by hand with
  `gh workflow run release-scan.yml -f tag=vX.Y.Z`.
- Keep the Discord join button in the README header. It is the owner's community server.
- This repo is fully open source: the whole source and a LICENSE, nothing held back.

## Going public

Only after the owner says yes. Then, in the same turn:

1. Set the `VT_API_KEY` secret if it is missing, then add the `Protect default branch` ruleset (no delete, no force push). The command is in the
   `github-repo-standard` skill.
2. Fill the contributors block in the README Credits with the real people and agents.
3. Run the skill's `check.py` on the repo and fix every FAIL before flipping it public.
