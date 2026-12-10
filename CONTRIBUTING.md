# Contributing to HaloCord-Sunbird

Thanks for helping. Bug reports, ideas and pull requests are all welcome.

## Reporting a bug

[Open an issue](https://github.com/DavidHiFi/HaloCord-Sunbird/issues/new) and include:

- what you did, what you expected and what happened instead
- your Sunbird version (User Settings > Sunbird Settings) and the plugin's version
- the plugin's lines from Sunbird's log, or a screenshot

Never paste anything that holds your Discord token, such as request headers or the contents of Discord's local storage.

## Suggesting a feature

Open an issue that says what you want to do and why. If it is a HaloCord, Vencord or BetterDiscord plugin you miss, name it and link it.

## Sending a pull request

1. Fork the repo and create a branch from `main`.
2. Install Rust with `rustup`. The nightly toolchain the plugins need installs itself from `plugins/rust-toolchain.toml`.
3. Before you push, run:
   - `cargo test` for the shared logic
   - `cargo hcs build` for every plugin
   - `cargo clippy --all-targets` and fix what it raises
4. Keep each pull request to one change, and say in the description how you tested it in Sunbird.

## How the repo is laid out

- `plugins/hc-<name>/` holds one plugin each. It is a small Rust crate built for wasm with Sunbird's SDK. Add its folder name to the `members` list in `plugins/Cargo.toml`; only listed plugins are built.
- `crates/hcs-logic/` holds the plain logic the plugins share. Put anything you can test without Discord here, with a test.
- `crates/hcs/` is the build tool behind `cargo hcs`.

Every plugin setting gets a plain title, a one-line description and a sensible default. Plugins never send data off the machine unless that is their whole point and the setting says so.

## License

By contributing, you agree that your work is released under this repo's [EUPL-1.2 license](LICENSE).
