# Contributing to HaloCord-Sunbird

Thanks for helping. Bug reports, plugin ideas and pull requests are all welcome. Coding agents should read [AGENTS.md](AGENTS.md), which has every detail.

## Reporting a bug

[Open an issue](https://github.com/DavidHiFi/HaloCord-Sunbird/issues/new) and include:

- what you did, what you expected and what happened instead
- your Sunbird version, Discord build and the plugin's version
- the plugin's lines from Sunbird's Runtime Console, or a screenshot

Never attach anything with your Discord token in it. If one slips into an issue, change your Discord password straight away.

## Suggesting a plugin

Open an issue that says what you want and why. If it's a HaloCord, Vencord or BetterDiscord plugin, link it. Check the [Sunbird catalog](https://sunbird.tools) first.

## Sending a pull request

1. Install [Rust](https://rustup.rs) and [Sunbird](https://sunbird.tools), then clone the repo.
2. Make a branch from `main`, like `feat/hc-watch-user` or `fix/copy-media-link`.
3. For a new plugin, copy the closest one in `plugins/` and follow "Adding a new plugin" in [AGENTS.md](AGENTS.md).
4. Every choice a user might change is a setting with a title, a one-line description and a default.
5. Give a new plugin a `section` and a one-line `blurb` under `[package.metadata.hcs]`, and add a `changes/<name>.md` note.
6. Run `cargo test`, `cargo clippy --all-targets` and `cargo hcs build`, then try the plugin in a real Sunbird.
7. Keep each pull request to one change, and say how you tested it.

Leave the README plugin list, `CHANGELOG.md` and the `members` line alone. A job rebuilds them after each merge.

## License

By contributing, you agree that your work is released under this repo's [EUPL-1.2](LICENSE) license, the same as Sunbird.
