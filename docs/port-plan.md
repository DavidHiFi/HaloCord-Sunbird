# Port plan

HaloCord moves from Electron and Yapfast onto Sunbird, which runs Discord's own native client (Phoenix).
Every HaloCord plugin was a Vencord-style React plugin or a Yapfast Rust/iced feature, so none copy over as-is.
Each one is rewritten as a small Rust plugin against Sunbird's plugin interface.

## How a Sunbird plugin works on Windows

- A plugin is a Rust crate built for `wasm32-unknown-unknown` with the `sunbird-sdk` crate (toolchain `nightly-2026-11-20`, `build-std`, size-optimised).
- Sunbird's `plugin-pack` tool runs binaryen's `wasm-opt`, wraps the module as a component and writes `<name>.wasm`.
- Sunbird loads `<name>.wasm` from its plugin folder (`%LOCALAPPDATA%\DiscordPhoenix\sunbird\plugins` on Windows) at start, and the local debug shell takes a new copy live with `PUT http://127.0.0.1:4242/plugins/<name>` (header `X-Sunbird-Token` from `debug-shell-token`). No clicks needed.
- What a plugin can add on desktop: rows in the message menu and in the person / channel / server menus, slash commands, pages and dialogs with Discord's own sliders, checkboxes, dropdowns and switches, a panel above the account row, decorations on members, authors, channels and messages, toasts and banners, shortcuts, gateway event listeners, Discord API calls (by grant), and its own native library (the `native` grant).
- Settings declared with `#[derive(sunbird_sdk::Settings)]` show on the plugin's own page under Sunbird Settings, with a reset.
- Theming on desktop is not CSS. A theme sets nine values: four backgrounds, accent, normal text, muted text, border colour and a corner radius scale. No blur, glass, selectors or hover edges.

## Already covered by Sunbird (not ported, would be duplicates)

Message latency, send timestamps, favourite anything, new server settings, message logger, platform marks, read all, call timer, no reply mention, view raw, clear URLs, reverse image search, stream quality unlock (Custom Stream Quality), translate, text replace, typing indicator, voice indicator, themes, font changer, Spotify tweaks, collapse channels, notification volume, session notifier, relationship notifier, anonymise file names, quick delete, bigger stream preview.

## Ports cleanly (this pass, in order)

1. Copy User Mention: a row on the person menu copies `<@id>`. Only needs the menu row and the clipboard.
2. Copy User URL: a row on the person menu copies `https://discord.com/users/<id>`. Same shape as 1.
3. Copy Media Link: a message menu row, shown only when the message has a picture, video or file, copies every link (one per line).
4. Copy Sticker Link: a message menu row, shown only on messages with stickers, copies each sticker's picture link.
5. Mocha Look: the MochaCord colours (Catppuccin Mocha base, MochaCord blue accent) as a live Sunbird theme, every colour and the corner scale in settings.
6. Quick Mention: a message menu row that types the author's mention into the message box. Uses the "insert into message box" call.

## Needs work (next passes, in order)

7. Direct Message Opener: a `/dm <user id>` command; needs the write grant and opening a DM by id. Clean, but it needs a safe way to prove it opens a real DM.
8. (dropped) Relationship Notifier: Sunbird's own catalog already has a relationship-notifier plugin.
9. Watch User: banner when a chosen person comes online or joins voice. Needs presence events, which Sunbird passes untyped.
10. More User Tags and Staff tag: member and author decorations. Needs each user's flags, which plugins only get from raw JSON.
11. Mute All Servers: done (`plugins/hc-mute-all-servers`). Ships switched off with a confirm box.
12. Pause Invites Forever: done (`plugins/hc-pause-invites-forever`). Ships switched off. Changes a real server, so proof only on a test server.
13. Sort Friends, Dead Members, Last Active, Message Fetch Timer, Better Blocked Users: pages built from Discord API reads.
14. Copy File Contents, Fix File Extensions, Download All, Embedded URLs: need the http grant to Discord's file host.
15. Auto Camera Off: needs to change the outgoing voice state (gateway send hook, desktop only). Fake Voice is done inside the Stream Deck plugin (`plugins/hc-deck`): fake mute, deafen and camera rewrite the outgoing voice state, cut mic mutes for real while others still see you unmuted, and fake game adds a game to your presence. Fake stream cannot work: Phoenix gives plugins no way to announce a stream without really sharing a screen, so the key shows N/A.
16. Lyrics Status: done (`plugins/hc-lyrics-status`), switched off. It reads the playing song from SESSIONS_REPLACE. Putting the cover on Dopamine's own activity needs a local activity hook Sunbird lacks, so the cover shows in the song panel only.
17. Quick Msg, Message Burst and AntiLog Premium: done (`plugins/hc-quick-msg`, `plugins/hc-message-burst`, `plugins/hc-antilog-premium`), all switched off. Message Burst holds back the merged message with a request hook, which may leave a failed copy on screen; a silent cancel needs a Sunbird change.
18. Purge DMs: done (`plugins/hc-purge-dms`), switched off, asks before it starts. Deletes only your own plain messages and replies, paced, and waits out every rate limit.

## Vencord and Equicord ports (porter-1)

- Show Connections (partial): a person menu row opens a page of their connected accounts. Phoenix has no profile slot for plugins, so the list cannot sit inside the profile popout itself (fork K).
- At Someone: the send hook swaps @someone for a random member's mention, with `:` autocomplete for the word. Ships switched off because it changes what you send.
- Better Invites: inviter and expiry under each invite, and a preview row that joins the server as a guest. Ships switched off because the preview joins on your account.
- Better Mutual Servers (partial): the list opens as a page from the person menu, with join dates and top roles. The profile tab needs a profile slot on Desktop (fork K).
- Better Plus Reacts: the send hook turns `+:emoji:` into a reaction on the newest message, one more plus per message further back. Ships switched off because it reacts on your account.
- Better Poll Details (partial): counts, shares and bars under each poll from the message data. Discord's own "show results" button cannot be hidden from a plugin.
- Better Time Mention (partial): `/time` with a list of every timestamp style as you type, which it types into your message box or replies with. Discord's own `@time` list cannot take plugin rows (fork change `new:time-completion`).
- Bypass Pin Prompt (partial): its own Pin Now and Unpin Now rows beside Discord's, which pin at once. Discord's own Pin row still asks, since plugins cannot change its prompt. Ships switched off because it pins on the server.
- Bypass Status (partial): banners for pings in chosen servers and channels and DMs from chosen people, your status read from the session list. Clicking the banner cannot jump to the message (fork E), the sound needs a sound call (fork change `new:play-sound`), and the open channel is skipped even when Discord is in the background (fork change `new:window-focus`).
- Cancel Friend Request (partial): a right-click row on people with a pending outgoing request cancels it. The button on their profile needs a profile hook (fork K). Ships switched off because it changes your friends list.
- Channel Badges (partial): every badge, label, color and the one-badge setting. The badges are colored text with no pill background or hover tooltip, since channel-row decorations draw text and icons only (fork change `new:decoration-pill`).
- Decode Base64: a message row shows each decoded piece with copy buttons, and a second row copies it straight away. Which row comes first follows the click setting.
- Google That: `/googlethat` sends a search link, with the engine, custom engine, hyperlink and embed settings. Ships switched off because it sends a message as you.
- Hop On: the pattern and the link to open are settings, blocked people are skipped, with a cooldown and a skip-my-own switch added. Ships switched off because it opens another program.

## Cannot port (and why)

- The MochaCord glass, blur, hover rings, panel layout, rounded and full voice avatars, server rail and folder side looks: Phoenix draws with its own GPU renderer, not web pages, so there is no CSS to restyle. Only the nine theme values carry over (item 5).
- HaloCord window features (transparency, own title bar, tray motion): those were Electron window code. Sunbird owns the window.
- BetterDiscord and Vencord plugins that patch React components: there is no React in Phoenix.
- Old voice panel parts tied to the browser voice stack: Krisp and Speex switches, VST host, spatial audio, WebRTC stats chip. Phoenix's voice engine is native; these return only through the voice module below.

## Where the coming voice settings module plugs in

The stereo patcher (stereo, multi-channel, unlocked bitrate, flat pass-through) becomes one HaloCord-Sunbird plugin, `halocord-voice`, in two halves:

- The audio half is a native library loaded through Sunbird's `native` grant. It hooks Phoenix's voice encoder setup to set channels, bitrate and the voice processing switches. This part is being written separately.
- The settings half is the plugin's controls: stereo on or off, channel count, bitrate slider (with marks at 64, 96, 128, 256 and 510 kbps), and switches for echo cancellation, noise suppression and auto gain (all off means flat pass-through). Each is a Sunbird setting with a default and a reset.

Placement, in order of preference:

1. Inside Discord's Voice & Video page. Sunbird has no way to put controls there today. This needs change A below. Once it lands the plugin mounts its section under Discord's own input and output controls, the way the voice panel sat in the old HaloCord.
2. Until then, the same controls draw on the plugin's own page under Sunbird Settings.

The old HaloCord voice panel had: echo cancellation, noise suppression, auto gain, stereo, adaptive packet time, Opus bitrate (min, target, max), constant bitrate, DTX, encoder complexity, error correction, packet time limits, capture rate, extra mics and speakers with gain, and an equaliser. The voice module should cover the first nine; extra devices and the equaliser need Phoenix audio graph hooks and come later.

## Sunbird changes that would help (not sent upstream yet)

- A. A `voice-settings` mount slot: let `ui::mount("voice-settings", node)` draw a plugin's nodes inside Discord's Voice & Video settings page. Sunbird already finds GPUI views by type name and already draws native settings pages, so this joins those two. Blocks item 1 of the voice module placement.
- B. Typed user flags in member and author decorations, so tag plugins need not read raw JSON. Helps items 9 and 10.
- C. A typed `PRESENCE_UPDATE` payload. Helps item 9.

## TestCord ports (E to P)

Ported from TestCord's own plugins by porter-5. Every row ships switched off when it sends as you.
- Embed Builder (`plugins/hc-embed-builder`): slash commands that reply with embed JSON and copy it; the site link is a setting.
- Freaky (`plugins/hc-freaky`): slash command that sends as you, so it ships off; ending emojis and chance are settings.
- Grammar (`plugins/hc-grammar`): send hook; fixes the original blocking every capital when its block list was empty.
- Grammar Fix (`plugins/hc-grammar-fix`): send hook; the original's dictionary link is gone, so the list is a setting plus an optional link you choose; links are never capitalised.
- Leet Text (`plugins/hc-leet-text`): slash command that sends as you, so it ships off.
- Poll Maker (`plugins/hc-poll-maker`): slash command that sends as you, so it ships off; icon, option cap and error text are settings.
- Profanity Filter (`plugins/hc-profanity-filter`): send hook; fixes the original sending the unfiltered text; drops or sends a duck when nothing is left.
- Profile Media (`plugins/hc-profile-media`): person menu with four rows; reads the profile through Discord's own API; size, format and server profile are settings.
- Icon Export (`plugins/hc-icon-export`): slash command that copies, never sends; type and format are options, the default format is a setting.
- First Message Guard (`plugins/hc-first-message-guard`): send hook; there is no channel-select event, so moving channels is seen at your next send there, and the original's dialog became 'send it again', with a confirm window (0 for none); servers and DMs are separate settings.
- Nyaaa (`plugins/hc-nyaaa`): send hook plus a command; the header button became a shortcut, and edits are left alone because Sunbird has no edit hook; code, links, mentions and emojis are never touched.
- Message Statistics (`plugins/hc-message-statistics`): send hook that only counts, kept a year in local storage; the settings panel became `/mystats full`, and `/mystats reset` clears it.
- OpSec (`plugins/hc-op-sec`): send hook running the original's 745 rules through the host regex, cached once. Reading nearby messages for context was left out because the send hook cannot read the chat; the possessive fixer was dropped because it added 's to every capitalised word; ellipses and spaces before quotes now survive; curly quotes work (the original's were a no-op); the custom swaps default empty instead of an insult.
- Mute Unmute Servers (`plugins/hc-mute-unmute-servers`): guild menu row with four children plus four slash commands; server list from GET /users/@me/guilds, private chats from GET /users/@me/channels; the same PATCH bodies as TestCord. The private chat mute sends only muted and mute_config for each chat, since the plugin can't read the client's existing override store.
- Metadata Scanner (`plugins/hc-metadata-scanner`): message action; downloads the picture with http fetch (link, then Discord's copy) and reads JPEG EXIF, WebP chunks and PNG tEXt, zTXt and iTXt with a small built-in inflate. Shown with choose, which gives the report and up to three buttons.
- Friend joins note (`plugins/hc-friend-joins-note`): gateway READY, GUILD_CREATE and VOICE_STATE_UPDATE keep a seat map; RELATIONSHIP_ADD, UPDATE and REMOVE plus a one-time read of your friends list keep the friend set. Names come from the event or the local store. Read-only.
- Mod alert (`plugins/hc-mod-alert`): gateway READY, GUILD_CREATE, VOICE_STATE_UPDATE and the role events keep owner, role permissions and seats; member roles come from the event or the local store. Read-only.
- Message Cleaner (`plugins/hc-message-cleaner`): channel menu action and declared /purge and /stoppurge commands; pages the channel with discord get and deletes with discord_write, waiting out 429s. PurgeMessages is folded in as /purge.
- Leave All Groups (`plugins/hc-leave-all-groups`): lists group DMs with discord get and leaves each with a discord_write DELETE, silent by default. The original had no keep list and left groups you own.
- Fast PFP (`plugins/hc-fast-pfp`): message action with two children; downloads with http fetch, base64-encodes in the plugin and sends PATCH /users/@me through discord_write.
- Personify (`plugins/hc-personify`): slash command (Sunbird's send hook is synchronous, so the rewrite can't run on every message); http fetch to an OpenAI-style chat endpoint, reply read with json Value.
- Good Person (`plugins/hc-good-person`): messages send hook for outgoing text; rewrite intercept on MESSAGE_CREATE and MESSAGE_UPDATE with set_content for incoming text.
- Message Tags (`plugins/hc-message-tags`): message action with one child per tag plus Clear; message-content decoration for the tag line; plugin storage per message; /tags command in place of TestCord's toolbox dialog.
- Femboy Command (`plugins/hc-femboy-command`): slash command plus http fetch of each site's JSON API; rating lock added to every search and checked on every post. XBooru, TBIB and FemboyFinder left out: no reliable safe filter, and FemboyFinder's site is gone.
- Mutual Server Members (`plugins/hc-mutual-server-members`): guild menu row opening a dialog with a server dropdown, search input and bots toggle; one SQL join over the client's member cache (members Discord has loaded, as TestCord's GuildMemberStore). TestCord's type-two-IDs mode is covered by the dropdown, which lists every server you are in.
- Mini Games (`plugins/hc-mini-games`): the game rides in zero-width characters after the fallback text, byte for byte TestCord's wire format; one throttled SQL scan of cached DM messages rebuilds each game; MessageContentMarkup decorator on the latest move; conditional Play message action with a choose list; user menu row with Tic-tac-toe and the three RPS opening moves; SHA-256 commit and reveal with a hand-written hash; nonces from an entropy pool stirred by gateway traffic and timestamps, since wasm32 has no random source. TestCord's in-chat buttons become the Play menu, because Sunbird has no buttons inside messages.
