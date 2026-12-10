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
- **Save Favorite GIFs** lists every favourite GIF on a page from `/savegifs` or the GIF picker's right-click menu, and copies all the links, only the ones that still load, or only the dead ones. It reads the list from Discord, or from the client's cache, and can copy the link you send or the picture file.

### Chat

- **Quick Mention:** a message menu row that types the author's mention into your message box, with or without a space after it.
- **Husk:** a message menu row that reacts with the husk emoji, or any emoji you set. Ships switched off, since it adds reactions as you.
- **I Love Spam:** shows messages Discord would fold away as from a "likely spammer", new ones and older ones alike.
- **Implicit Relationships:** `/implicit` opens a page of people you talk to who are not your friends, closest first, with buttons to mention them or copy their ID.
- **Ingtoninator** (off until you turn it on): adds "ington" to one word of each message you send. A button by the message box and `/ingtoninator` turn it on or off, and a setting picks how often.
- **Ignore Activities:** hides chosen games, streams, music and other activities from your status, by name or app id or by kind. Only what others see changes. A script plugin, set up in [plugins/hc-ignore-activities](plugins/hc-ignore-activities/README.md).
- **Universal Mention:** a `/mention` command that finds anyone in the server, everyone Discord has seen, or only people you have DMs with, and types their mention into your message box, even when they cannot see the channel.
- **New User Indicator:** marks accounts made in the last few days beside their name in chat and in member lists, with the days, label and colour your choice.
- **Normalize Links:** turns Canary, PTB and old discordapp.com message links you send into plain discord.com links, so they open for everyone.
- **Forward Details:** shows under a forwarded message which channel and server it came from and when it was first sent, with a jump link.
- **Dead Members:** marks messages from people who have since left the server.
- **Message Load Timer:** shows how long a channel's messages took to load. It only watches and never sends a request.
- **Song Link:** opens a shared song in the music service you use, through song.link, or copies its song page.
- **Reply Ping Control:** choose whether replies to your messages ping you: always, never from people you list, or always from people you list.
- **Ping Notifications:** a desktop banner when you are pinged, get a DM, or a friend talks in a server, with the channel name and @names filled in. Skips muted servers, muted channels, blocked people and the channel you are reading. Ships off so it does not double up with Toast Notifications.
- **In Role:** `/inrole` or the menu on a message that mentions a role opens a page of who has that role, with Mention and Copy ID on each row. Lists the members this client has loaded.
- **Mutual Group DMs:** a Mutual Groups tab on profiles (on desktop, a row on a message's menu) listing the group DMs you share with that person, with links to open or copy each one.
- **Polish Wording** (off until you turn it on): tidies messages as you send them. It adds missing apostrophes, and can also write contractions in full, add capital letters and add full stops. Code is left alone.
- **Pin Icon** marks pinned messages with a small pin and the word Pinned under their text. It learns which messages are pinned from what the client loads and from live pin changes, and can remember them across restarts.
- **Message Colors** finds color codes in messages, like #FF0042, rgb(255, 0, 66) or hsl(340, 100%, 50%), and shows each as a colored swatch with its code under the message.
- **Message Link Embeds** shows a preview of the message a Discord message link points to, as a quote under the message with the link: who wrote it, where, and what it says. It reads the client's cache first and asks Discord only when needed, and can be limited to or kept away from listed servers, channels and people.
- **More Commands** adds 42 slash commands in five groups, each with its own switch: 24 faces like `/lenny` and `/smug`, fun ones (`/choose`, `/rolldice`, `/flipcoin`, `/ask`, `/randomnumber`, `/gifroulette`), text ones (`/transform`, `/wordcount`, `/mock`, `/slap`, `/freaky`, `/morse`, `/uwuify`), only-you ones (`/ping`, `/echo`, `/gettime`) and pictures (`/randomanimal`, `/nekos`, off until you turn them on). Answers can go only to you, names can share a start like `mc-`, and every sent message can be uwuified. Ships switched off because it sends messages as you.
- **Repeat Messages** adds a Repeat row to the message menu with two choices: send the message again, or send it again as a reply to the original. Stickers go too, and the message's files are listed by name and link under the text, since a plugin cannot upload them. Mentions are sent without pinging anyone unless you turn that on. Ships switched off because it sends messages from your account.
- **Scheduled Messages** sends a message later. Use `/schedule send` with the message and a time such as `10m`, `1h 30m`, `5:30pm` or `tomorrow 9:00`, or start a message with `!later` and a time. `/schedule list` shows what is waiting, and `/schedule cancel` or `clear` stops them. It sends at most 3 a minute and tries a refused message 3 times. Files and the grey preview messages are left out, since a plugin cannot upload files or draw fake messages. Ships switched off because it sends messages from your account.

### Voice

- **Voice Count:** shows how many people sit in each voice channel at the end of its row, and marks full channels.

### Notifications

- **Reaction Logger:** tells you when someone reacts to one of your messages, in DMs, servers or both, with a bot filter and a quiet time so one message does not ping you over and over.
- **Toast Notifications:** shows a banner for new messages and friend requests, with filters for DMs, group DMs, friends and chosen channels.
- **Notify User Changes:** a person menu row that tells you when they change status, move in voice or send a message.
- **Last Online:** shows how long ago someone went offline, after their name in your DM list.

### People and servers

- **Boost Counts:** a server menu row that lists who boosts the server and how many times, with avatars and a total.
- **Blocked List:** a searchable page of everyone you blocked, opened from the plugin's settings, with a copy button on each person.
- **I Remember You**: keeps a list of the people you talk with, per server, so you still have their names and IDs if you lose a server. It saves server owners, members of servers you own, the people in your DMs, and anyone you reply to or mention. `/remembered` shows the list, with Copy all for a text copy.
- **Profile Sets** saves your profile as a named set and puts it back later: display name, avatar, banner, about me, pronouns, profile colours and custom status. Use `/profileset save`, `load`, `list` and `delete`; with no name, load and delete show a list to pick from. It asks before changing your profile, skips an avatar that has not changed, and each part can be left out of loading. Server profiles, avatar decorations, profile effects, nameplates and name styles are left out. Ships switched off because it changes your account.

### Look

- **Plain Folder Icon:** shows one plain folder picture on each server folder in place of the four small server icons, tinted by the folder's colour when the picture link asks for it.
- **Mocha Look:** MochaCord's Catppuccin Mocha colours and rounder corners. Each of the eight colours and the corner roundness is its own setting.
- **Quick Theme Switcher** steps through your themes with shortcuts: Ctrl+Shift+Right and Left for the next and previous theme, Up to turn it back on, Down to bring Discord's look back, Ctrl+Alt+T or `/theme` for a list to pick from, and Ctrl+Shift+Alt+R to read the list again. Themes are the files in the themes folder plus any CSS links you add. Every shortcut can be changed or turned off. Ships switched off because its default keys are the message box's word-select keys.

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
