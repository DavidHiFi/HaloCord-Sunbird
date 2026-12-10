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
- **Download All Attachments:** a message menu row that hands every picture, video and sound in a message to your browser, or copies all their links. Other file types only when you turn that on.
- **Avatar Grabber:** an `/avatar` command that gives the full-size picture link of anyone's avatar, yours when you name nobody.
- **Channel Gallery:** a header button and `/gallery` that show every picture in the open channel or DM as a grid, with open, jump and copy buttons and a Load more button.

### Chat

- **Quick Mention:** a message menu row that types the author's mention into your message box, with or without a space after it.
- **New User Indicator:** marks accounts made in the last few days beside their name in chat and in member lists, with the days, label and colour your choice.
- **Normalize Links:** turns Canary, PTB and old discordapp.com message links you send into plain discord.com links, so they open for everyone.
- **Forward Details:** shows under a forwarded message which channel and server it came from and when it was first sent, with a jump link.
- **Dead Members:** marks messages from people who have since left the server.
- **Message Load Timer:** shows how long a channel's messages took to load. It only watches and never sends a request.
- **Song Link:** opens a shared song in the music service you use, through song.link, or copies its song page.
- **Better Formatting:** write `^^small^^`, `%%caps%%`, `##wide##`, `&&flip&&` and more, and the text between the marks goes out in that style.
- **No Bullet Points:** lines you start with `-`, `*` or `+` go out as you typed them instead of turning into a bulleted list.
- **Fake URL:** a `/fakeurl` command that sends a link showing one text and opening another address. Discord still shows the real address before it opens. Ships switched off.
- **Text Commands:** `/annoil`, `/clap` and `/bold`, which change your text before it goes out. Ships switched off.
- **Auto Vaporwave:** every message you send goes out in full-width letters. Ships switched off.
- **Abbreviation:** writes out short forms like brb and idk in full when you send, with your own list. Ships switched off.
- **Define:** a `/define` command that looks a word up in the free dictionary at dictionaryapi.dev and shows what it means.
- **Chinese Whispers:** a `/whisper` command that runs text through several languages with Google's free translator and back, for a garbled result.
- **ChatGPT:** a `/chatgpt` command that asks an OpenAI-style chat service with your own key. The key starts empty.
- **Quick React:** a message menu row with your own list of emoji, server emoji too, and an All of them row. Ships switched off.
- **Bookmarks:** privately bookmark messages past Discord's 50-pin limit, then open them from `/bookmarks` or a header button.

### Voice
- **Clear My Server Mute:** lifts a server mute or deafen on your own account as soon as it lands, when your rights in that server allow it. Ships switched off.
- **Bring Them Along:** when you join a voice channel, moves the people you list into it from other channels of that server, once each. Ships switched off.

- **Voice Count:** shows how many people sit in each voice channel at the end of its row, and marks full channels.

### Notifications
- **Break Reminder:** reminds you to take a break after each stretch on Discord.
- **Calendar:** a month calendar from a header button or `/calendar`, with notes per day, reminders and a copy button for a Discord timestamp.

- **Reaction Logger:** tells you when someone reacts to one of your messages, in DMs, servers or both, with a bot filter and a quiet time so one message does not ping you over and over.
- **Toast Notifications:** shows a banner for new messages and friend requests, with filters for DMs, group DMs, friends and chosen channels.
- **Notify User Changes:** a person menu row that tells you when they change status, move in voice or send a message.
- **Last Online:** shows how long ago someone went offline, after their name in your DM list.

### People and servers
- **Copy Server:** server menu rows that copy its info, its roles and channels, or its emoji.
- **Client Side Badges:** shows the badges you pick on your own profile. Only you see them and nothing is sent to Discord. Ships switched off.

- **Boost Counts:** a server menu row that lists who boosts the server and how many times, with avatars and a total.
- **Blocked List:** a searchable page of everyone you blocked, opened from the plugin's settings, with a copy button on each person.
- **Bulk Friend Remove:** a button that lists your friends with tick boxes and a search, and removes the ticked ones after you confirm, with a stop button. Ships switched off.
- **Close All DMs:** closes every one-to-one DM at once from a person or server menu, after you confirm. Group DMs stay. Messages are not deleted. Ships switched off.
- **Profile Copy:** a person menu row that copies their avatar, name, bio, pronouns, banner and colours onto your profile. Your own profile is saved first and Undo puts it back. Ships switched off.
- **Clone Emoji:** a message menu row that copies a custom emoji from a message into a server where you may add emojis, or copies its picture link. Ships switched off.

### Account tools

These act as you on Discord, so each one comes switched off. Turn one on in Sunbird Settings when you want it.

- **Mute All Servers:** a server menu row that mutes every server you are in with no end date, hides @everyone and role pings, and marks everything read, after a yes or no box. Each part is a setting.
- **Pause Invites Forever:** a server menu row on servers you own or manage that stops all invites with no end date, and a row to turn them back on.
- **Quick Msg:** `/quickmsg <text>` sends a silent message and deletes it after the wait you set.
- **Message Burst:** a message you send within a few seconds of your last one is added to that message instead of sent on its own.
- **AntiLog Premium:** AntiLog Delete on your own messages, and `/silentpurgeenhanced <count>`, edit a message to a stand-in before deleting it so message loggers keep only the stand-in.
- **Lyrics Status:** shows the line of the song playing in Dopamine, Spotify or TIDAL as your custom status, with synced lyrics from LrcLib, a song panel with the cover, a pause button and timing nudges, and paced saves that stay under Discord's limit.
- **Purge DMs:** a row on a person's right-click menu that deletes every message you sent in your DM with them, newest first, after a yes or no box. A dialog shows the count, each deleted line and a Stop button. Pace, a count cap and the feed length are settings.

### Look
- **Auto Theme Switcher:** switches between a light and a dark theme by the time of day, from your themes folder or online links.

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
