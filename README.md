<div align="center">

<img src="docs/images/preview.png" alt="HaloCord-Sunbird: plugins for Sunbird, the mod for Discord's native desktop client" width="100%">

# HaloCord-Sunbird

**HaloCord's plugins and MochaCord look, rebuilt for [Sunbird](https://github.com/sunbird-tools/sunbird) on Discord's native desktop client.**

Small, fast Rust plugins. Every label, colour and choice is a setting.

<a href="#installation">
<img src="https://img.shields.io/badge/%F0%9F%9A%A7%20IN%20DEVELOPMENT-2EA043?style=for-the-badge&labelColor=161B22" alt="In development: read the install guide" height="42">
</a>
<a href="https://discord.gg/PETWgTfS9x">
<img src="https://img.shields.io/badge/JOIN%20THE%20DISCORD-5865F2?style=for-the-badge&logo=discord&logoColor=white&labelColor=161B22" alt="Join the Discord server" height="42">
</a>

<br><br>

<img src="https://img.shields.io/github/license/DavidHiFi/HaloCord-Sunbird?style=flat-square&label=license&color=8957E5&labelColor=161B22" alt="License: EUPL-1.2">
<img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-DB6D28?style=flat-square&labelColor=161B22" alt="Platforms: Windows and Linux">
<img src="https://img.shields.io/badge/needs-Sunbird-1F6FEB?style=flat-square&labelColor=161B22" alt="Needs Sunbird">

</div>

---

## Installation

There is no release yet. Until there is, build the plugins yourself:

1. Install [Sunbird](https://sunbird.tools) and sign in to Discord through it.
2. Install [Rust](https://rustup.rs). The right nightly toolchain installs itself on the first build.
3. Clone this repo and run `cargo hcs build` in it. The plugins land in `dist/`.
4. Run `cargo hcs install`. With Sunbird's developer shell on, each plugin loads straight away. Otherwise they are copied into Sunbird's plugin folder and load the next time Sunbird starts.
5. Turn each plugin on and change its settings in **User Settings > Sunbird Settings > Plugins**.

## Features

### Copy things

- **Copy User Mention:** a row on a person's right-click menu that copies their `<@id>` mention.
- **Copy User URL:** copies a link to a person's profile, as a web link or a `discord://` app link, with no preview card when pasted.
- **Copy Media Link:** copies the links of every picture, video and file in a message, with the choice of original or proxy links.
- **Copy Sticker Link:** copies a sticker's picture link at the size you pick, or its animation file.
- **Copy File Contents:** a message menu row that copies the text inside an attached text or code file, so you can paste it anywhere.
- **Copy Profile Colors:** a person menu row that copies the two colours of their profile theme, as plain hex, labelled hex or RGB.
- **Voice Download:** a message menu row that opens or copies the audio file of a voice message.
- **Icon Export:** `/icons` copies every emoji and sticker in the server as a Markdown table, JSON or a plain link list.
- **Metadata Scanner:** adds Scan Metadata to messages with pictures: camera, lens and date details, the photo's location with an Open map button, PNG text chunks and Stable Diffusion prompts. Copies the full report. Leaves out the upload metadata stripper, since Sunbird has no hook on a file before it is sent.

### Chat

- **Quick Mention:** a message menu row that types the author's mention into your message box, with or without a space after it.
- **New User Indicator:** marks accounts made in the last few days beside their name in chat and in member lists, with the days, label and colour your choice.
- **Normalize Links:** turns Canary, PTB and old discordapp.com message links you send into plain discord.com links, so they open for everyone.
- **Forward Details:** shows under a forwarded message which channel and server it came from and when it was first sent, with a jump link.
- **Dead Members:** marks messages from people who have since left the server.
- **Message Load Timer:** shows how long a channel's messages took to load. It only watches and never sends a request.
- **Song Link:** opens a shared song in the music service you use, through song.link, or copies its song page.
- **Embed Builder:** `/embedbuild` and `/embedfield` build a rich embed as JSON for a webhook site such as Discohook, and copy it for you. Only you see the reply.
- **Freaky:** `/freakytransform` sends your text in curly script letters, with a chance of a tongue or a heart on the end. Off until you switch it on.
- **Grammar:** puts capitals after full stops and adds the apostrophe to words like dont and im as you send them, with your own skip lists. Off until you switch it on.
- **Grammar Fix:** your own word swaps, a capital at the start and a full stop at the end of messages you send, with an optional dictionary link. Off until you switch it on.
- **Leet Text:** `/leet` sends your text in 1337 speak, or shows it only to you. Off until you switch it on.
- **Poll Maker:** `/poll question | option | option` sends a numbered poll with up to ten options. Off until you switch it on.
- **Profanity Filter:** takes the words on your own list out of messages you send, with a shortcut (Ctrl+Alt+P) to pause it. Off until you switch it on.
- **First Message Guard:** holds back your first message after you move to another channel, puts it back in the box, and sends it when you press Enter again. Off until you switch it on.
- **Nyaaa:** turns what you send into cute nya speak with faces and tildes, `!Atlas` on its own becomes Atlas-chan~, and `/nyaaa` sends one line of it. Ctrl+Alt+N pauses it. Off until you switch it on.
- **Message Statistics:** counts the messages you send each day, and `/mystats` shows today, the week, month and year, your best day, average and streak against a daily goal. Counts stay on this computer.
- **OpSec:** autocorrects the messages you send in English, and Italian if you switch it on: contractions, about 500 common misspellings and joined words, punctuation, spaces, capitals and a closing full stop. Code, links, mentions and emoji are left alone. Ships off.
- **Message Cleaner:** deletes your own messages in a channel, newest first: the last 10, 50 or 200, or all of them, from a channel's right-click menu or /purge with an amount, channel and gap. /stoppurge or Stop cleaning ends a run. Settings for the gap, an age limit, leaving system messages, retries with a check that the message is really gone, progress toasts and how far back to look. Only ever touches your own messages. Ships switched off.
- **Personify:** adds /persona: rewrites what you type in a voice you describe through an AI address you choose (Groq's free tier by default) with your own key, shows the rewrite with Send, Send my original and Cancel, and refuses empty or runaway rewrites. The key starts empty, so nothing leaves the PC until you add one. Ships switched off.
- **Good Person:** swaps slurs, sexual words, insults, brainrot and TestCord's annoyances for harmless nouns and verbs, in what you send and in other people's messages before Discord shows them. Code is left alone, each list has its own switch, and you can add your own words and replacement lists. Changed messages get a small mark line you can turn off. The slur pattern now also catches the double-g spellings TestCord's pattern missed, without catching Nigeria or Niger. Ships switched off.
- **Message Tags:** adds Tags to a message's menu (TODO, Important, Question, Funny, or your own list) to put private labels on it or take them off, draws the tags under the message, and /tags lists tagged messages newest first with links that jump to each, filtered by tag or text. Tags stay on this PC.
- **Femboy Command:** adds /femboy, which posts a random safe-rated femboy picture from Danbooru, Safebooru, Konachan or Yande.re, trying the next site when one fails. Each site has its own switch and tags, a safe rating is always forced, and the preview option shows it only to you. Ships switched off because it sends messages.
- **Mini Games:** plays tic-tac-toe and rock, paper, scissors in DMs. Start one from a person's right-click menu, then pick Play on the latest game message to move. The board and whose turn it is show under the message. Rock, paper, scissors seals your move first so nobody can peek, and it checks the reveal. Moves travel hidden in normal messages in TestCord's own format, so Sunbird and TestCord users can play each other. Off until you switch it on, because it sends messages.

### Voice

- **Voice Count:** shows how many people sit in each voice channel at the end of its row, and marks full channels.

### Notifications

- **Reaction Logger:** tells you when someone reacts to one of your messages, in DMs, servers or both, with a bot filter and a quiet time so one message does not ping you over and over.
- **Toast Notifications:** shows a banner for new messages and friend requests, with filters for DMs, group DMs, friends and chosen channels.
- **Notify User Changes:** a person menu row that tells you when they change status, move in voice or send a message.
- **Last Online:** shows how long ago someone went offline, after their name in your DM list.
- **Mute Unmute Servers:** mutes or unmutes every server you're in, or your open DMs and group DMs, from a server's right-click menu or /muteall, /unmuteall, /muteprivate and /unmuteprivate. Asks first, waits between servers and retries once when Discord says slow down. Ships off.
- **Friend joins note:** shows a notice with their picture when a friend joins a voice channel, naming the channel and server. Can also tell you when they move, skip channels you are already in, ignore people by ID, and wait a set time between notices per friend.
- **Mod alert:** shows a notice when the server's owner, an admin or a moderator joins the voice channel you are in. You pick which ranks count and what makes a moderator, and it can also check who is already there when you join. Banner only: Sunbird has no sound for plugins yet.

### People and servers

- **Boost Counts:** a server menu row that lists who boosts the server and how many times, with avatars and a total.
- **Blocked List:** a searchable page of everyone you blocked, opened from the plugin's settings, with a copy button on each person.
- **Profile Media:** right-click a person to open or copy their avatar or banner at full size, PNG, WebP or JPG, with an optional server profile.
- **Leave All Groups:** leaves all your group DMs at once from /leavegroups or a server's right-click menu. Asks first with the groups named, leaves quietly where Discord allows, keeps groups you own and any you list, waits between groups and retries when Discord says slow down. Ships switched off.
- **Fast PFP:** adds Use as my profile to messages with pictures: makes the picture your profile picture or your banner. Picks between pictures when there are several, asks first, checks the type and size, and shows Discord's own reason when it says no. Ships switched off.
- **Mutual Server Members:** adds Mutual Server Members to a server's right-click menu. Pick a second server and it lists everyone in both, with pictures, a search box, a bots switch, a click that copies a mention, ID or name, and Copy list for the lot.

### Look

- **Mocha Look:** MochaCord's Catppuccin Mocha colours and rounder corners. Each of the eight colours and the corner roundness is its own setting.

### Stream Deck

- **Stream Deck Keys:** HaloCord's Stream Deck keys working on Sunbird: mute, deafen, camera, share a chosen screen, push to talk, push to mute, voice mode and leave call, plus fake mute, fake deafen, fake camera, cut mic and fake game. Each key shows OFFLINE or N/A in place of an error dot when it cannot act. Setup is in [streamdeck/README.md](streamdeck/README.md).

## Notes

> [!NOTE]
> **Early days.** These are the first plugins of a bigger port. The plan, with what ports cleanly, what needs work and what cannot come across, is in [docs/port-plan.md](docs/port-plan.md).

> [!IMPORTANT]
> **Stereo and voice.** HaloCord's stereo patcher (stereo, more channels, higher bitrate, untouched audio) is coming as its own plugin. Its settings will sit with Discord's Voice & Video settings.

> [!WARNING]
> **Client mods break Discord's terms.** Sunbird and these plugins change how the Discord client behaves. Use them at your own risk.

<details>
<summary><b>Building from source</b></summary>

<br>

You need Rust with `rustup`. The plugins build for `wasm32-unknown-unknown` on the nightly toolchain pinned in `plugins/rust-toolchain.toml`, the same one Sunbird uses.

```sh
cargo hcs build            # every plugin, packed into dist/
cargo hcs build --dev      # keeps panic messages, for debugging
cargo hcs build hc-mocha-look
cargo hcs install          # load or copy into Sunbird
cargo hcs status           # is Sunbird's developer shell up?
cargo test                 # the shared plugin logic
```

The first build installs Sunbird's `plugin-pack` and downloads Binaryen's `wasm-opt` into `.tools/`. Set `WASM_OPT` to use a `wasm-opt` you already have. No build step opens a window.

The plain logic each plugin uses (mentions, links, sticker sizes, the theme colours) lives in `crates/hcs-logic`. It is tested on your own machine, so `cargo test` needs no Discord.

</details>

## Contributing

Bug reports with Sunbird's log, ideas for HaloCord plugins to bring across, and pull requests all help.

<a href="CONTRIBUTING.md">
<img src="https://img.shields.io/badge/%F0%9F%A4%9D%20HOW%20TO%20CONTRIBUTE-8957E5?style=for-the-badge&labelColor=161B22" alt="How to contribute" height="36">
</a>

## Star history

Thanks for every star.

<a href="https://www.star-history.com/?repos=DavidHiFi%2FHaloCord-Sunbird&amp;type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=DavidHiFi/HaloCord-Sunbird&amp;type=date&amp;theme=dark&amp;legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=DavidHiFi/HaloCord-Sunbird&amp;type=date" />
    <img alt="DavidHiFi/HaloCord-Sunbird GitHub star history" src="https://api.star-history.com/chart?repos=DavidHiFi/HaloCord-Sunbird&amp;type=date" />
  </picture>
</a>

## Credits

- **Author:** Myself, [DavidHiFi](https://github.com/DavidHiFi)

<!-- contributors:start -->
- **Contributors:** [SickoHours](https://github.com/SickoHours), [Zak](https://github.com/ZakJavaScript) and [Kurtzon](https://github.com/kurtzonaudio). Who does what is in [CONTRIBUTORS.md](CONTRIBUTORS.md).
- **AI coding agents:** [Claude Code](https://github.com/anthropics/claude-code)

<p>
  <a href="https://github.com/DavidHiFi"><img src="https://github.com/DavidHiFi.png?size=96" width="48" height="48" alt="DavidHiFi" title="DavidHiFi"></a>
  <a href="https://github.com/SickoHours"><img src="https://github.com/SickoHours.png?size=96" width="48" height="48" alt="SickoHours" title="SickoHours"></a>
  <a href="https://github.com/ZakJavaScript"><img src="https://github.com/ZakJavaScript.png?size=96" width="48" height="48" alt="Zak" title="Zak"></a>
  <a href="https://github.com/kurtzonaudio"><img src="https://github.com/kurtzonaudio.png?size=96" width="48" height="48" alt="Kurtzon" title="Kurtzon"></a>
  <a href="https://github.com/anthropics/claude-code"><img src="https://github.com/claude.png?size=96" width="48" height="48" alt="Claude Code" title="Claude Code"></a>
</p>
<!-- contributors:end -->

| Who | What |
|---|---|
| **Sunbird** ([sunbird-tools/sunbird](https://github.com/sunbird-tools/sunbird), [sunbird.tools](https://sunbird.tools)) | The mod these plugins run in: its plugin SDK, `plugin-pack` and the plugin interface. The build settings in `plugins/` follow Sunbird's own. |
| **Catppuccin** ([catppuccin/catppuccin](https://github.com/catppuccin/catppuccin)) | The Mocha palette behind Mocha Look's default colours. |

Built on [Sunbird](https://github.com/sunbird-tools/sunbird) and [Rust](https://www.rust-lang.org), with [Binaryen](https://github.com/WebAssembly/binaryen) and [wit-bindgen](https://github.com/bytecodealliance/wit-bindgen).

> Missing or wrong credit? [Open an issue](https://github.com/DavidHiFi/HaloCord-Sunbird/issues/new) and I'll fix it.

## Disclaimers

Most of this project's code was developed with AI coding agents, including Claude Code. No single AI agent made the project.

The plugins never change your account and never send messages for you. Most only read what Discord already shows you, and write to your clipboard or your message box when you pick their menu row. Some read more from Discord itself: Boost Counts asks Discord for a server's boost list, Copy File Contents downloads the attached file, and the notification plugins watch Discord's live events. Song Link is the one plugin that talks to anyone else: it sends the song link you picked to song.link to find it in other music services.

<div align="center">
<br>
<sub>Not affiliated with Discord Inc. or the Sunbird project. Requires Sunbird and a Discord account.</sub>
</div>
