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
11. Mute All Servers: one press mutes every server. Changes your settings in bulk, so it ships switched off with a confirm dialog.
12. Pause Invites Forever: server menu row on servers you manage. Changes a real server, so proof only on a test server.
13. Sort Friends, Dead Members, Last Active, Message Fetch Timer, Better Blocked Users: pages built from Discord API reads.
14. Copy File Contents, Fix File Extensions, Download All, Embedded URLs: need the http grant to Discord's file host.
15. Auto Camera Off: needs to change the outgoing voice state (gateway send hook, desktop only). Fake Voice is done inside the Stream Deck plugin (`plugins/hc-deck`): fake mute, deafen and camera rewrite the outgoing voice state, cut mic mutes for real while others still see you unmuted, and fake game adds a game to your presence. Fake stream cannot work: Phoenix gives plugins no way to announce a stream without really sharing a screen, so the key shows N/A.
16. Lyrics Status: needs the http grant and Discord's custom status call. Large; its own pass.

## Vencord and Equicord ports (porter-2)

- Plain Folder Icon (partial): draws one picture on each server folder. Phoenix gives plugins no way to draw its own folder glyph in the folder colour, so the picture comes from a web link (Twemoji's folder by default). Fork change `new:plain-folder-glyph` would close the gap.
- Universal Mention (partial): a `/mention` command with a name list as you type, read from Discord's saved people. Phoenix gives plugins no way to add people to the `@` list itself, so fork change `new:mention-completions` would make it work the original way.
- Husk: a message menu row (Phoenix has no hover bar for plugins) that reacts with the husk emoji, looking for one of that name in the server first. Ships switched off.
- Ignore Activities (partial): a script plugin that takes hidden activities out of the presence Discord sends (gateway op 3). The Rust interface cannot rewrite outgoing frames yet (upstream changes 316, 1833 and 1834). Activities are listed by name or app id because plugins cannot add toggles to the Registered Games page.
- I Love Spam: clears the likely-spammer user flag from message authors on new messages and loaded history, so Discord has nothing to fold away. Not yet seen against a real flagged account.
- Implicit Relationships (partial): `/implicit` opens a page in place of the Implicit tab on the Friends page, which plugins cannot add to (`new:friends-tab`). It reads Discord's affinity list (a read, nothing is sent) and adds non-friends from your DMs.
- Ingtoninator: done. The send hook changes the text; the composer button needs the composer-actions slot, which this build may lack, so `/ingtoninator` flips it too. Ships off because it changes what you send.
- Reply Ping Control: done. Changes the mentions on incoming replies to you as they arrive (gateway rewrite), so nothing is sent.
- Ping Notifications: done. Mutes come from the cache (server mute, channel and category overrides). Not ported: the Do Not Disturb check, since plugins cannot read your status yet.
- In Role: done. `/inrole` plus a message menu row for role mentions. Not ported: the row on a role's own right-click menu, since plugins cannot add to role menus yet.
- Mutual Group DMs: done as a profile tab; desktop shows it from a message's menu. Missing fork hook: jumping straight into a channel, so rows open the group's link instead.
- Polish Wording: done. The send hook runs the same four fixes. Equicord's sentence splitter never split on a full stop, so capitals only came after ? and !; this one splits on full stops too, skipping "...", "e.g." and "Mr.". Ships off because it changes what you send.
- I Remember You: done. Saves from the client's cache (owners, members of servers you own, and the people in your DMs, which Equicord's skipped) and from your own sent messages (replies and mentions). The list lives in the plugin's storage and opens as a page from `/remembered`, since there is no settings-page slot.
| PinIcon | hc-pin-icon | Ported. Phoenix has no pinned flag in its cache, so the plugin reads `pinned` from loaded messages, the pins list and live message updates. The pin sits under the content, not in the top corner, since plugins can only draw there. |
| MessageColors | hc-message-colors | Ported. Plugins cannot restyle text inside a message, so the colors show as swatches on a line under it instead of coloring the code in place. Reads hex (short and long), rgb(), rgba() and hsl(); skips links and code. |
| MessageLinkEmbeds | hc-message-link-embeds | Ported. The preview is a quote drawn under the message (author, channel, text, attachment count) instead of a rich embed card, since plugins cannot draw embeds. Keeps the allow and block list. |
| SaveFavoriteGIFs | hc-save-favorite-gifs | Ported. Copies the list to the clipboard instead of saving a text file, since plugins cannot write files. Adds a broken-links copy and GIF picker menu rows. |
| MoreCommands | hc-more-commands | Ported, ships off. 42 of 49 commands. Left out: systeminfo and getuptime (no browser details), countdown (one message per command), friendcloud and imgtogif (need canvas and file upload), anime-boys (unreviewed Reddit posts), transform's normalize (no Unicode tables). |
| QuickThemeSwitcher | hc-quick-theme-switcher | Ported, ships off. Host shortcuts instead of a page key listener; themes folder plus a CSS link list instead of Vencord's theme settings. The list is read on each press instead of every 2 seconds. The Recent sort is replaced by as-listed, since the host gives no file dates. Adds a pick list, a command and settable keys. |
| RepeatMessages | hc-repeat-messages | Ported, ships off. Two child rows (Repeat, Repeat and reply) replace holding Shift. Files are listed as links, as the original does; forwarded files are included. Adds settings for the row name, the file list, stickers, pinging mentions and pinging on reply. |
| ScheduledMessages | hc-scheduled-messages | Partial, ships off. A `/schedule` command and a start word replace the chat bar button and time picker; a deferred sleep loop replaces setInterval. Keeps the per-minute limit, check interval and notes, adds late-message and retry settings. Missing: files (no upload API) and the grey phantom messages (no fake-message API). |
| ProfileSets | hc-profile-sets | Partial, ships off. A `/profileset` command with a pick list replaces the settings tab; loading changes the profile through discord_write after asking, since Phoenix has no profile editor to fill. Covers display name, avatar, banner, about me, pronouns, colours and custom status. Missing: server profiles, decorations, effects, nameplates and name styles. |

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
