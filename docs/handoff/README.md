# Handoff: where the plugin port stands

Written 11 December 2026 when DavidHiFi handed the work to [Biszare](https://github.com/Biszare).
Updated 10 December 2026 after the first full work session.
Start here. Everything below is on GitHub, nothing lives only on DavidHiFi's PC.

## The goal

Every HaloCord, TestCord, Equicord and Vencord plugin DavidHiFi used should work in Sunbird (Discord's native Phoenix client), none missing.
On top of that: the stereo patcher inside Voice & Video, the Stream Deck functions, a native title bar with glass and the Catppuccin Mocha icon, and no white-out or see-through glitches.

## Where it stands

Updated 12 December 2026.

- `main` has 292 plugin folders, all building and passing the checks.
- 50 plugins are still missing. They are in [still-missing.tsv](still-missing.tsv). The triage in [triage-2026-12-10.md](triage-2026-12-10.md) sorts each row into buildable now, partly buildable, or needs a new fork hook (and names the hook). Some hook letters there are now done: hook H (message box text) landed in fork `b9be8dce`.
- On 12 December 21 rows came off the list because SickoHours and DavidHiFi ported them in #48 to #73 (Staff Tag, More User Tags, Pin DMs, Disguise, Stream Proof, Show Hidden Things, the HaloCord Engine voice tools and more).
- [queue-x.tsv](queue-x.tsv) and [queue-y.tsv](queue-y.tsv) are the next two work queues, split so two people or agents can work side by side without touching the same files.
- The fork's `main` is at `df168463` (SickoHours' app links, file picking, clipboard, drawn-message marks and send-as-account). The plugin pin moves there in its own pull request.
- Server Search is held out of the installed set until its startup crash is proven fixed.

## The two repos

- This repo, [DavidHiFi/HaloCord-Sunbird](https://github.com/DavidHiFi/HaloCord-Sunbird): the plugins, themes and the Stream Deck plugin.
- The fork, [DavidHiFi/sunbird](https://github.com/DavidHiFi/sunbird): Sunbird itself with the extra hooks plugins need. Real Sunbird bugs go upstream to `sunbird-tools/sunbird`.

## Open pull requests

- #72 Fake DMs (draft, DavidHiFi). Its fork change (sunbird#20) is merged, so it can move to the shared pin.
- #66 HaloCord Engine studio input profile (draft, DavidHiFi).
- sunbird#17 stereo on Linux (draft, SickoHours).

## Work in progress

These branches are pushed. They are not finished, and neither is ready to merge as it stands.

| Repo | Branch | What is in it |
|---|---|---|
| sunbird fork | `hook-h-composer-read` | Probe for the composer read hook (hook H). It reaches the live entity state through `modal::entity_state` and logs it. The plugin-facing hook is not written yet. |
| plugins | `fix/server-search-startup` | Server Search waits for the server list before adding its button. The startup crash is not proven fixed, so the plugin stays out of the installed set. |

The branches named in the previous handoff are merged or superseded: `hooks-a`, `hooks-b`, `hooks-c`, `hooks-voice`, `wave4-x`, `wave4-y`, `porter-3c`, `porter-5d`, `feat/voice-plugins`, `qa` and `ven-qz`. Start from `main`.

## How to carry on

1. Pick the WIP branch above, or a row in `queue-x.tsv` or `queue-y.tsv`. The second column says which fork hook it needs.
2. Build the hook in the fork first, on its own branch, and open a PR there.
3. Port the plugin here as `plugins/hc-<name>`. Copy the shape of a finished plugin that uses a similar hook.
4. Give it a plain one-line blurb (what it does for the user, no code words). `cargo hcs readme` rebuilds the README list.
5. Open a PR. Merge it yourself once it is green.

The briefs the agents worked from are in [notes/](notes/). The most useful ones:

- [WAVE4-BRIEF.md](notes/WAVE4-BRIEF.md) and [PORTER-BRIEF.md](notes/PORTER-BRIEF.md): how a port is done, step by step.
- [sdk-surface.md](notes/sdk-surface.md): what a Sunbird plugin can and cannot do.
- [hooks-a.md](notes/hooks-a.md), [hooks-b.md](notes/hooks-b.md), [voice-hooks.md](notes/voice-hooks.md): which fork hooks exist and which plugins each one unlocks.
- [vencord-equicord.tsv](notes/vencord-equicord.tsv) and [testcord-halocord-own.tsv](notes/testcord-halocord-own.tsv): the full parity sheets, one row per plugin.
- [sunbird-builtin.tsv](notes/sunbird-builtin.tsv): plugins Sunbird already does itself, so they are not ported.

File paths in the notes (like `H:\` or `D:\Agent Work`) are DavidHiFi's PC. Read them as "the local checkout".

## Rules for this repo

- Merge with a real merge commit: `gh pr merge <n> --merge --match-head-commit <sha>`.
- Never use `--auto`. There are no required checks, so it merges red PRs straight away.
- The checks are "Test and lint" (tests, `cargo clippy` with warnings as errors, `cargo hcs readme --check`) and "Build plugins". Both must be green before a merge.
- When a port is a friend's own work, commit it with them as the author so they show in GitHub's contributors list:
  - Kurtzon: `Kurtzon <106899549+kurtzonaudio@users.noreply.github.com>`
  - SickoHours: `SickoHours <140125502+SickoHours@users.noreply.github.com>`
  - Zak: `Zak <215701473+ZakJavaScript@users.noreply.github.com>`
- Merge SickoHours' PRs when they are green. Talk to him first if one breaks something.
- Never rewrite commits already on `main`.
- Fake Voice, Long Message to File, Navidrome RPC and Last.fm start switched off on purpose. Keep it that way.
- Never commit secrets. Plugin settings that hold a token use the `secret` setting type.
