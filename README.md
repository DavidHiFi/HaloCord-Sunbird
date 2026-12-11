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

<!-- plugins:start (made by `cargo hcs readme` from each plugin's [package.metadata.hcs]; edit those, not this list) -->

### Copy things

- **Avatar Grabber:** an `/avatar` command that gives the full-size picture link of anyone's avatar, yours when you name nobody.
- **Channel Gallery:** a header button and `/gallery` that show every picture in the open channel or DM as a grid, with open, jump and copy buttons and a Load more button.
- **Copy File Contents:** a message menu row that copies the text inside an attached text or code file, so you can paste it anywhere.
- **Copy Media Link:** copies the links of every picture, video and file in a message, with the choice of original or proxy links.
- **Copy Profile Colors:** a person menu row that copies the two colours of their profile theme, as plain hex, labelled hex or RGB.
- **Copy Sticker Link:** copies a sticker's picture link at the size you pick, or its animation file.
- **Copy User Mention:** a row on a person's right-click menu that copies their `<@id>` mention.
- **Copy User URL:** copies a link to a person's profile, as a web link or a `discord://` app link, with no preview card when pasted.
- **Decode Base64:** a message menu row that shows and copies the base64 text in a message, decoded.
- **Download All Attachments:** a message menu row that hands every picture, video and sound in a message to your browser, or copies all their links. Other file types only when you turn that on.
- **Icon Export:** `/icons` copies every emoji and sticker in the server as a Markdown table, JSON or a plain link list.
- **Metadata Scanner:** adds Scan Metadata to messages with pictures: camera, lens and date details, the photo's location with an Open map button, PNG text chunks and Stable Diffusion prompts. Copies the full report. Leaves out the upload metadata stripper, since Sunbird has no hook on a file before it is sent.
- **View Raw Variant:** View raw in the right-click menu of people, channels and servers, to read or copy their raw data.
- **Voice Download:** a message menu row that opens or copies the audio file of a voice message.
- **Zip Preview:** shows what is inside a ZIP file sent in chat.

### Chat

- **7TV Emotes:** 7TV's global emotes, plus any emote sets you name, in the message box's `:` list and in `/7tv`, sent as image links. Uses 7TV's free public list, no account or key. Ships switched off.
- **AI Chat:** `/ai` asks Groq, or any service that speaks the OpenAI chat format, and shows the answer only to you. It remembers the chat until you say `/ai reset`. Bring your own key; the key box starts empty. Ships switched off.
- **At Someone:** turns @someone in a message you send into a mention of a random person in the channel. Ships switched off.
- **Better Formatting:** write `^^small^^`, `%%caps%%`, `##wide##`, `&&flip&&` and more, and the text between the marks goes out in that style.
- **Better Invites:** shows who sent an invite and when it expires under the message, and can preview a server before joining. Ships switched off.
- **Bookmarks:** privately bookmark messages past Discord's 50-pin limit, then open them from `/bookmarks` or a header button.
- **ChatGPT:** a `/chatgpt` command that asks an OpenAI-style chat service with your own key. The key starts empty.
- **Chinese Whispers:** a `/whisper` command that runs text through several languages with Google's free translator and back, for a garbled result.
- **Content Warning:** hides messages holding words you pick under a spoiler until you click them, attachments included.
- **Custom Commands:** your own slash commands that send a saved message, with `{{blanks}}` to fill in and an option to show it only to you.
- **Dead Members:** marks messages from people who have since left the server.
- **Define:** a `/define` command that looks a word up in the free dictionary at dictionaryapi.dev and shows what it means.
- **Embed Builder:** `/embedbuild` and `/embedfield` build a rich embed as JSON for a webhook site such as Discohook, and copy it for you. Only you see the reply.
- **Femboy Command:** adds /femboy, which posts a random safe-rated femboy picture from Danbooru, Safebooru, Konachan or Yande.re, trying the next site when one fails. Each site has its own switch and tags, a safe rating is always forced, and the preview option shows it only to you. Ships switched off because it sends messages.
- **First Message Guard:** holds back your first message after you move to another channel, puts it back in the box, and sends it when you press Enter again. Off until you switch it on.
- **Forward Details:** shows under a forwarded message which channel and server it came from and when it was first sent, with a jump link.
- **Freaky:** `/freakytransform` sends your text in curly script letters, with a chance of a tongue or a heart on the end. Off until you switch it on.
- **Ghosted:** a ghost counter at the top of the server list and a ghost beside the names of people whose DMs you have not answered, with a list to open or clear them.
- **GIF Collections:** right-click a GIF in the GIF picker to add it to a collection, then pick from your collections in their own window, with rename, move, import, export and reset.
- **Good Person:** swaps slurs, sexual words, insults, brainrot and TestCord's annoyances for harmless nouns and verbs, in what you send and in other people's messages before Discord shows them. Code is left alone, each list has its own switch, and you can add your own words and replacement lists. Changed messages get a small mark line you can turn off. The slur pattern now also catches the double-g spellings TestCord's pattern missed, without catching Nigeria or Niger. Ships switched off.
- **Google That:** a `/googlethat` command that sends a search link for what you type, on Google or nine other engines or your own. Ships switched off.
- **Grammar Fix:** your own word swaps, a capital at the start and a full stop at the end of messages you send, with an optional dictionary link. Off until you switch it on.
- **Grammar:** puts capitals after full stops and adds the apostrophe to words like dont and im as you send them, with your own skip lists. Off until you switch it on.
- **Hop On:** opens Fortnite (or any link you set) when someone in the channel you have open says "hop on fortnite" or matches your own pattern. Ships switched off.
- **I Love Spam:** shows messages Discord would fold away as from a "likely spammer", new ones and older ones alike.
- **Invisible Chat:** hides secret text inside a normal message behind a password, in the same format as Vencord's and Equicord's InvisibleChat, so both sides can read each other. The lock button by the message box writes one, and Reveal hidden text on a message's menu opens one; a line under hidden messages shows what they say when a saved password fits.
- **Leet Text:** `/leet` sends your text in 1337 speak, or shows it only to you. Off until you switch it on.
- **Message Cleaner:** deletes your own messages in a channel, newest first: the last 10, 50 or 200, or all of them, from a channel's right-click menu or /purge with an amount, channel and gap. /stoppurge or Stop cleaning ends a run. Settings for the gap, an age limit, leaving system messages, retries with a check that the message is really gone, progress toasts and how far back to look. Only ever touches your own messages. Ships switched off.
- **Message Colors:** finds color codes in messages, like #FF0042, rgb(255, 0, 66) or hsl(340, 100%, 50%), and shows each as a colored swatch with its code under the message.
- **Message Link Embeds:** shows a preview of the message a Discord message link points to, as a quote under the message with the link: who wrote it, where, and what it says. It reads the client's cache first and asks Discord only when needed, and can be limited to or kept away from listed servers, channels and people.
- **Message Load Timer:** shows how long a channel's messages took to load. It only watches and never sends a request.
- **Message Statistics:** counts the messages you send each day, and `/mystats` shows today, the week, month and year, your best day, average and streak against a daily goal. Counts stay on this computer.
- **Message Tags:** adds Tags to a message's menu (TODO, Important, Question, Funny, or your own list) to put private labels on it or take them off, draws the tags under the message, and /tags lists tagged messages newest first with links that jump to each, filtered by tag or text. Tags stay on this PC.
- **Mini Games:** plays tic-tac-toe and rock, paper, scissors in DMs. Start one from a person's right-click menu, then pick Play on the latest game message to move. The board and whose turn it is show under the message. Rock, paper, scissors seals your move first so nobody can peek, and it checks the reveal. Moves travel hidden in normal messages in TestCord's own format, so Sunbird and TestCord users can play each other. Off until you switch it on, because it sends messages.
- **More Commands:** adds 42 slash commands in five groups, each with its own switch: 24 faces like `/lenny` and `/smug`, fun ones (`/choose`, `/rolldice`, `/flipcoin`, `/ask`, `/randomnumber`, `/gifroulette`), text ones (`/transform`, `/wordcount`, `/mock`, `/slap`, `/freaky`, `/morse`, `/uwuify`), only-you ones (`/ping`, `/echo`, `/gettime`) and pictures (`/randomanimal`, `/nekos`, off until you turn them on). Ships switched off because it sends messages as you.
- **New User Indicator:** marks accounts made in the last few days beside their name in chat and in member lists, with the days, label and colour your choice.
- **No Bullet Points:** lines you start with `-`, `*` or `+` go out as you typed them instead of turning into a bulleted list.
- **Normalize Links:** turns Canary, PTB and old discordapp.com message links you send into plain discord.com links, so they open for everyone.
- **Nyaaa:** turns what you send into cute nya speak with faces and tildes, `!Atlas` on its own becomes Atlas-chan~, and `/nyaaa` sends one line of it. Ctrl+Alt+N pauses it. Off until you switch it on.
- **OpSec:** autocorrects the messages you send in English, and Italian if you switch it on: contractions, about 500 common misspellings and joined words, punctuation, spaces, capitals and a closing full stop. Code, links, mentions and emoji are left alone. Ships off.
- **Personify:** adds /persona: rewrites what you type in a voice you describe through an AI address you choose (Groq's free tier by default) with your own key, shows the rewrite with Send, Send my original and Cancel, and refuses empty or runaway rewrites. The key starts empty, so nothing leaves the PC until you add one. Ships switched off.
- **Pin Icon:** marks pinned messages with a small pin and the word Pinned under their text. It learns which messages are pinned from what the client loads and from live pin changes, and can remember them across restarts.
- **Pin Without Asking:** Pin Now and Unpin Now rows on the message menu that skip the confirm prompt. Ships switched off.
- **Plus Reacts:** the number of plus signs before an emoji picks the message to react to, so `+++:emoji:` reacts to the third newest. Ships switched off.
- **Poll Details:** shows each poll answer's votes and share under the poll before you vote, with optional bars.
- **Poll Maker:** `/poll question | option | option` sends a numbered poll with up to ten options. Off until you switch it on.
- **Preview Message:** an eye button in the message box that shows your next message only to you, to see how it looks, without sending it. Also /preview. A script plugin, set up in [plugins/hc-preview-message](plugins/hc-preview-message/README.md).
- **Profanity Filter:** takes the words on your own list out of messages you send, with a shortcut (Ctrl+Alt+P) to pause it. Off until you switch it on.
- **Pronouns:** shows pronouns beside names in chat, from their profile or their server profile, with the format, colour and separator your choice.
- **Quick Mention:** a message menu row that types the author's mention into your message box, with or without a space after it.
- **Realtime Timestamps:** shows the exact second each message was sent, in 24 or 12 hour time or Discord's own format, in a small line under it.
- **Replace Google Search:** a message menu row that searches the message's text with the engine you pick: Google, DuckDuckGo, Brave, Bing, Yahoo, Yandex, GitHub, Reddit, Wikipedia, Startpage, Kagi or your own.
- **Reveal All Spoilers:** a message menu row that uncovers every spoiler in a message, text and images, and a switch to uncover spoilers in new messages as they arrive. Only this device changes. A script plugin, set up in [plugins/hc-reveal-all-spoilers](plugins/hc-reveal-all-spoilers/README.md).
- **Rich Magnet Links:** shows each magnet link's file name and size under the message, and adds a message menu row that copies the links. Sunbird can't open magnet links itself, so paste them into your torrent app.
- **Roblox Filter:** checks what you send for things that break Discord's rules and blocks it, censors it or swaps in safe words, with an override word and an optional hold on AutoMod words in servers. Off at first.
- **Search Utility:** search the web for a message's text or reverse-search its picture from the message menu, `/search` the web with your engine of choice, and `/urban` a word on Urban Dictionary. Ships switched off.
- **Sent From My Uname:** signs messages you send with Sent from my and Sunbird's version and your system, or your own text, with a skip word and a channel list. It changes what you send, so it is off at first.
- **Ship Calc:** /ship gives two names a love score that is always the same for the same pair. Off at first.
- **Silent Edit:** edits a message without the (edited) tag by sending the new text and deleting the old message. Off at first.
- **Silly Kitten:** turns what you send into cute kitten talk with faces like :3 and UwU, and `/kitten` switches it on and off. Links, mentions, emoji and code stay as they are. Ships switched off.
- **Slowmode Queue:** holds messages you send during slowmode and sends each one as soon as the wait is over, with a page to see or clear the queue. Off at first.
- **Small Caps:** /smallcaps writes your message in small capitals. Off at first, since it sends for you.
- **Song Link:** opens a shared song in the music service you use, through song.link, or copies its song page.
- **Space Out:** /spaceout puts a space, or a separator you choose, between every letter. Off at first.
- **Spotify Share Commands:** `/track`, `/album` and `/artist` share what you are playing on Spotify. Off at first.
- **Starify:** /starify wraps your message in sparkles, with both ends your choice. Off at first.
- **Summarize AI:** `/summary` sums up a channel's recent chat with your own AI key, shown only to you. Off at first, with the key empty.
- **Time Alog:** `/timealog` switches on deleting the messages you send after a delay you choose. Off at first.
- **Time Mention:** a `/time` command that makes timestamps from durations like 24m or 2 hours and zoned times like UTC 02:45, 0300 GMT+2 or Europe/Berlin 15:00, with every timestamp style to pick from.
- **Tone Indicators:** explains tone tags like /j or /srs in a line under the messages that use them, with your own tags and colour as settings.
- **Translate Premium:** translates every message from the people you pick, shown under the message. It asks Google Translate, so it is off at first.
- **Translate+:** translates a message from its right-click menu. Off at first.
- **Trigger Warning:** puts files whose names hold words you list under a spoiler, and spoilers GIF links from sites you list. Both lists start empty.
- **Trivia AI:** asks an AI of your choice about a message, with your own key. Off at first.
- **Tsundere Talk:** rewrites your outgoing messages in a cute tsundere voice with your own AI key. Off at first, with the key empty.
- **Unindent:** lines up pasted code in the code blocks you send. Off at first.
- **Unit Converter:** a message menu row that converts metric amounts to imperial or back, as the whole message or just the conversions.
- **Universal Mention:** a `/mention` command that finds anyone in the server, everyone Discord has seen, or only people you have DMs with, and types their mention into your message box, even when they cannot see the channel.
- **VAnalyzer:** a Check links row on messages that asks free safety services about each link and file in it, like a phishing list, how old the site is and whether it was archived before. Off at first, since it sends links to those services.
- **Vaporwave Text:** /vaporwave writes your message in wide letters. Off at first.
- **Vibe Check:** /vibe picks a random mood from the built-in list, your own list, or both. Off at first.
- **Webhook Send:** a page for posting a message or an embed through a webhook link you paste, with your recent webhooks saved on this device. Off at first, since it sends for you.
- **Wiki Lookup:** /wiki shows the Wikipedia summary for a topic, only to you unless you switch on sending. It asks Wikipedia, so it is off at first.
- **Word Bomb:** finds words for word-bomb games from a syllable, in English or French, and tracks the letters you still need. Off at first.
- **Word Count:** shows how many words and characters a message has, in a small line under it, once it passes a length you set.
- **Yaoi:** `/yaoi` posts a random yaoi picture, only in age-restricted channels. Off at first.
- **Yuri:** `/yuri` posts a random yuri picture, only in age-restricted channels. Off at first.
- **Zero Width Sanitizer:** takes zero-width spaces, direction marks and other hidden characters out of messages you send or edit, and leaves the joiners inside emoji alone. Off at first.

### Voice

- **Status While Active:** changes your status while you are in voice and puts it back after. Off at first.
- **Voice Channel Log:** keeps a list of who joined, left and moved in voice channels.
- **Voice Channel Search:** `/vcsearch name` finds voice and stage channels across all your servers, busiest first, as links you click to jump in. Only you see the list.
- **Voice Chat Utilities:** mute, move or disconnect everyone in a voice channel at once.
- **Voice Count:** shows how many people sit in each voice channel at the end of its row, and marks full channels.
- **Voice Server Info:** shows the address, place and owner of the voice server you are connected to. It looks the address up online, so it is off at first.
- **Voice Stats:** shows how long you have spent in voice with each person.
- **Webcam Start Notifier:** shows a short banner when someone in your voice call turns their camera on or off. The original played a sound, which needs a hook Sunbird does not have yet.

### Notifications

- **Break Reminder:** reminds you to take a break after each stretch on Discord.
- **Calendar:** a month calendar from a header button or `/calendar`, with notes per day, reminders and a copy button for a Discord timestamp.
- **Friend joins note:** shows a notice with their picture when a friend joins a voice channel, naming the channel and server. Can also tell you when they move, skip channels you are already in, ignore people by ID, and wait a set time between notices per friend.
- **Ignore Calls:** calls from people and group chats you pick stop ringing, set from their right click menu or a call message's menu. You can still join from the chat, and the caller sees it ring as usual. A script plugin, set up in [plugins/hc-ignore-calls](plugins/hc-ignore-calls/README.md).
- **Last Online:** shows how long ago someone went offline, after their name in your DM list.
- **Mod alert:** shows a notice when the server's owner, an admin or a moderator joins the voice channel you are in. You pick which ranks count and what makes a moderator, and it can also check who is already there when you join. Banner only: Sunbird has no sound for plugins yet.
- **Mute Unmute Servers:** mutes or unmutes every server you're in, or your open DMs and group DMs, from a server's right-click menu or /muteall, /unmuteall, /muteprivate and /unmuteprivate. Asks first, waits between servers and retries once when Discord says slow down. Ships off.
- **Notify User Changes:** a person menu row that tells you when they change status, move in voice or send a message.
- **Ping Notifications:** a desktop banner when you are pinged, get a DM, or a friend talks in a server, with the channel name and @names filled in. Skips muted servers, muted channels, blocked people and the channel you are reading. Ships off so it does not double up with Toast Notifications.
- **Reaction Logger:** tells you when someone reacts to one of your messages, in DMs, servers or both, with a bot filter and a quiet time so one message does not ping you over and over.
- **Reaction Tracker:** counts who reacts to your messages (with one emoji, or any), and where; `/reactionstats` shows the top people and channels. Off at first.
- **Reply Ping Control:** decides whether replies to your messages ping you, with lists of people who always or never ping you.
- **Silence Users:** stops chosen people's @mentions from pinging you or adding to server badges. Their messages still show. @everyone and role pings from them can be silenced too.
- **Status Bypass:** still shows a banner from chosen people, channels and servers while you are on Do Not Disturb (or another status you pick). Right-click one to let it through.
- **Toast Notifications:** shows a banner for new messages and friend requests, with filters for DMs, group DMs, friends and chosen channels.
- **Unread Count Badge:** shows how many unread messages each channel has.
- **Voice Join Messages:** tells you in a friend's DM when they join a voice channel.
- **Wellbeing:** a private record of your time on Discord, kept on this device, with gentle break nudges. Off at first.

### People and servers

- **Blocked List:** a searchable page of everyone you blocked, opened from the plugin's settings, with a copy button on each person.
- **Boost Counts:** a server menu row that lists who boosts the server and how many times, with avatars and a total.
- **Cancel Friend Request:** right-click someone you sent a friend request to and cancel it. Ships switched off.
- **Client Side Badges:** shows the badges you pick on your own profile. Only you see them and nothing is sent to Discord. Ships switched off.
- **Copy Server:** server menu rows that copy its info, its roles and channels, or its emoji.
- **Custom Folder Icons:** sets a custom picture on any server folder from the right-click menu of a server inside it.
- **Duplicate Category:** a Duplicate Category row on a category's right-click menu makes a new category with the same name and, if you like, the same permissions.
- **Event Pinner:** pin a server's events from its right-click menu so a deleted event is made again with the same name, time, place, cover and repeat, and edits on protected ones are undone. A window lists each event with Pin, Undo edits and Make again now, plus a log. Ships off.
- **Fast Delete Channels:** a Delete Channel Now row on a channel's right-click menu that deletes it without the confirm box.
- **Fast PFP:** adds Use as my profile to messages with pictures: makes the picture your profile picture or your banner. Picks between pictures when there are several, asks first, checks the type and size, and shows Discord's own reason when it says no. Ships switched off.
- **Friend Invites:** `/create-friend-invite`, `/view-friend-invites` and `/revoke-friend-invites`, answered only to you.
- **Friendship Ranks:** shows how long you have been friends with someone as a rank, from Sprout to Besties, beside names and on a friend's right-click menu.
- **GitHub Repos:** shows a person's public GitHub repositories, with stars, languages and their organizations, from their connected GitHub account.
- **I Remember You:** keeps a list of the people you talk with, per server, so you still have their names and IDs if you lose a server. It saves server owners, members of servers you own, the people in your DMs, and anyone you reply to or mention. `/remembered` shows the list, with Copy all for a text copy.
- **Implicit Relationships:** `/implicit` opens a page of people you talk to who are not your friends, closest first, with buttons to mention them or copy their ID.
- **In Role:** `/inrole` or the menu on a message that mentions a role opens a page of who has that role, with Mention and Copy ID on each row. Lists the members this client has loaded.
- **Leave All Groups:** leaves all your group DMs at once from /leavegroups or a server's right-click menu. Asks first with the groups named, leaves quietly where Discord allows, keeps groups you own and any you list, waits between groups and retries when Discord says slow down. Ships switched off.
- **Mutual Group DMs:** a Mutual Groups tab on profiles (on desktop, a row on a message's menu) listing the group DMs you share with that person, with links to open or copy each one.
- **Mutual Server Members:** adds Mutual Server Members to a server's right-click menu. Pick a second server and it lists everyone in both, with pictures, a search box, a bots switch, a click that copies a mention, ID or name, and Copy list for the lot.
- **Mutual Servers:** a person menu row that lists the servers you share with them, with when they joined and their highest roles.
- **Owner Crown:** shows the crown next to the server owner in the member list, even in large servers where Discord leaves it out.
- **Profile Media:** right-click a person to open or copy their avatar or banner at full size, PNG, WebP or JPG, with an optional server profile.
- **Relationship Indicators:** an icon after the names of friends and blocked people, in messages and the member list. Off at first.
- **Role Duplication:** `/duplicaterole` copies a role, with its colour, permissions and icon, in this server or into another one you manage. Off at first.
- **Roles Nahuy:** `/roleoverwrites` lists every category and channel where a role has its own rules, and which channels follow their category.
- **Server Backup:** `/backupsave` keeps a copy of a server's roles and channels on this device, and `/backuprestore` rebuilds them in a server you manage. Restore only adds, it never deletes. Off at first.
- **Server Diff:** keeps a picture of the channels, roles, emojis and settings of servers you choose, and shows what changed since, like a role gaining Administrator. Off at first.
- **Server Info:** shows facts about a server, opened from its right-click menu.
- **Server Pruner:** `/prune`, or a right click on any server, walks through the servers you joined one at a time with your message counts, and you pick Keep or Leave. Asks again before each leave. Ships switched off.
- **Show Connections:** a person menu row that lists their connected accounts, each opening its page or copying its name, with GitHub organizations on request.
- **Song Spotlight:** shows the songs people pick for their profile. Off at first.
- **Streaks:** shows a streak next to people you message every day. Off at first.
- **Timezones:** shows people's local time next to their messages and on their profile. Off at first.
- **Typing Friends:** a small panel above your account that lists the friends typing right now, and where.
- **User Flags:** `/flag` puts a coloured label (danger, warning, info or positive) under someone's messages. Off at first.
- **User Notes:** notes on people with no 500-person limit, from their right-click menu or `/note`, `/notes` to search, `/importnotes` to copy Discord's own notes in. Off at first.

### Account tools

These act as you on Discord, so each one comes switched off. Turn one on in Sunbird Settings when you want it.

- **Abbreviation:** writes out short forms like brb and idk in full when you send, with your own list. Ships switched off.
- **AntiLog Premium:** AntiLog Delete on your own messages, and `/silentpurgeenhanced <count>`, edit a message to a stand-in before deleting it so message loggers keep only the stand-in.
- **Auto Vaporwave:** every message you send goes out in full-width letters. Ships switched off.
- **Bring Them Along:** when you join a voice channel, moves the people you list into it from other channels of that server, once each. Ships switched off.
- **Bulk Friend Remove:** a button that lists your friends with tick boxes and a search, and removes the ticked ones after you confirm, with a stop button. Ships switched off.
- **Clear My Server Mute:** lifts a server mute or deafen on your own account as soon as it lands, when your rights in that server allow it. Ships switched off.
- **Clone Emoji:** a message menu row that copies a custom emoji from a message into a server where you may add emojis, or copies its picture link. Ships switched off.
- **Close All DMs:** closes every one-to-one DM at once from a person or server menu, after you confirm. Group DMs stay. Messages are not deleted. Ships switched off.
- **Fake URL:** a `/fakeurl` command that sends a link showing one text and opening another address. Discord still shows the real address before it opens. Ships switched off.
- **Husk:** a message menu row that reacts with the husk emoji, or any emoji you set. Ships switched off, since it adds reactions as you.
- **Ignore Activities:** hides chosen games, streams, music and other activities from your status, by name or app id or by kind. Only what others see changes. A script plugin, set up in [plugins/hc-ignore-activities](plugins/hc-ignore-activities/README.md).
- **Ingtoninator:** adds "ington" to one word of each message you send. A button by the message box and `/ingtoninator` turn it on or off, and a setting picks how often. Ships switched off.
- **Lyrics Status:** shows the line of the song playing in Dopamine, Spotify or TIDAL as your custom status, with synced lyrics from LrcLib, a song panel with the cover, a pause button and timing nudges, and paced saves that stay under Discord's limit.
- **Message Burst:** a message you send within a few seconds of your last one is added to that message instead of sent on its own.
- **Modes:** save sets of status, custom status and theme as modes and switch with one click, /mode or by itself at set times or in set servers. Shares modes as text and imports TestCord mode files. Ships off.
- **Mute All Servers:** a server menu row that mutes every server you are in with no end date, hides @everyone and role pings, and marks everything read, after a yes or no box. Each part is a setting.
- **Pause Invites Forever:** a server menu row on servers you own or manage that stops all invites with no end date, and a row to turn them back on.
- **Polish Wording:** tidies messages as you send them. It adds missing apostrophes, and can also write contractions in full, add capital letters and add full stops. Code is left alone. Ships switched off.
- **Profile Copy:** a person menu row that copies their avatar, name, bio, pronouns, banner and colours onto your profile. Your own profile is saved first and Undo puts it back. Ships switched off.
- **Profile Sets:** saves your profile as a named set and puts it back later: display name, avatar, banner, about me, pronouns, profile colours and custom status. Use `/profileset save`, `load`, `list` and `delete`. It asks before changing your profile. Server profiles, avatar decorations, profile effects, nameplates and name styles are left out. Ships switched off because it changes your account.
- **Purge DMs:** a row on a person's right-click menu that deletes every message you sent in your DM with them, newest first, after a yes or no box. A dialog shows the count, each deleted line and a Stop button. Pace, a count cap and the feed length are settings.
- **Quick Msg:** `/quickmsg <text>` sends a silent message and deletes it after the wait you set.
- **Quick React:** a message menu row with your own list of emoji, server emoji too, and an All of them row. Ships switched off.
- **Repeat Messages:** a message menu row that sends a message again, and a second row that sends it as a reply to the original. Stickers come along, and files are added as links.
- **Save Favorite GIFs:** copies the links of your favourite GIFs, all of them or only the ones that still load, newest first if you like, with `/savegifs` and `/saveworkinggifs`.
- **Scheduled Messages:** write a message now and have it sent later. Turn on schedule mode with the clock by the message box, then pick a time like 5m, tonight 8pm or tomorrow 9am. `/schedule`, `/scheduled`, `/reschedule`, `/schedule-now` and `/unschedule` manage the queue. A message that fails three times is held and you are told.
- **Sed Enhanced:** fix your last message by sending `s/find/replace/`, with regex, flags and a note when nothing changed.
- **Self Destruct:** a button by the message box; while it is on, each message you send is deleted after the wait you set, with a countdown under it.
- **Signature:** adds your signature under every message you send, with a button by the message box to turn it on and off, and `/signature`.
- **Split Large Messages:** sends a message over Discord's length limit as several messages, cut at lines or words, with a gap between parts and a slowmode check. `/split` does it on demand.
- **Spotify Activity Toggle:** a header button that shows or hides your Spotify activity on your profile. Off at first.
- **Spotify Controls:** a small Spotify player above your account panel. Off at first.
- **Status Presets:** save custom statuses and switch back to one in a click. Off at first.
- **Talk In Reverse:** a button by the message box that sends your messages backwards, keeping mentions and links readable.
- **Testfetch:** `/testfetch` shows an info card about your HaloCord setup, for bug reports. Off at first.
- **Text Commands:** `/annoil`, `/clap` and `/bold`, which change your text before it goes out. Ships switched off.
- **Versions:** `/versions` shows which Sunbird build and system you run, only to you, with an option to copy it for a bug report.
- **Wakatime:** counts your Discord time in WakaTime with your own WakaTime key, and `/wakatime` shows its status. Off at first, with the key empty.
- **Write Upper Case:** starts every sentence you send with a capital letter, leaving code and words you list alone.

### Look

- **Auto Theme Switcher:** switches between a light and a dark theme by the time of day, from your themes folder or online links.
- **Channel Badges:** colored badges at the end of each channel row: Text, Voice, Forum, Thread and the other types, plus Locked, NSFW and Rules. Every badge can be hidden, renamed and recolored.
- **IRC Colors:** gives every person their own colour, worked out from their id like an IRC client, the same colour Vencord's IrcColors gives them. It shows as a dot after their name and in the member list, or colours their name and message text. Only this device changes. A script plugin, set up in [plugins/hc-irc-colors](plugins/hc-irc-colors/README.md).
- **Mocha Look:** MochaCord's Catppuccin Mocha colours, including every button, list row, tick box, switch, text box and scrollbar state, so nothing turns white when you point at it or press it. Each colour is its own setting, with a switch to go back to the defaults. Corner roundness stays at Discord's own size by default, because Sunbird's corner reshaper can draw white boxes and see-through menus.
- **Plain Folder Icon:** shows one plain folder picture on each server folder in place of the four small server icons, tinted by the folder's colour when the picture link asks for it.
- **Quick Theme Switcher:** steps through your themes with Ctrl+Shift and the arrow keys or `/theme` commands, from Sunbird's themes folder and theme links you list. Desktop only.
- **Restart Button:** a button at the top right of the channel header that restarts Discord, with an optional confirm box and an optional Ctrl+Shift shortcut. On at first.
- **Top Bar:** a small panel above your name with a live clock, the date and how long Discord takes to answer, each one switchable, in 24 or 12 hour time. Desktop only.

### Stream Deck

- **Stream Deck Keys:** HaloCord's Stream Deck keys working on Sunbird: mute, deafen, camera, share a chosen screen, push to talk, push to mute, voice mode and leave call, plus fake mute, fake deafen, fake camera, cut mic and fake game. Each key shows OFFLINE or N/A in place of an error dot when it cannot act. Setup is in [streamdeck/README.md](streamdeck/README.md).

### Privacy

- **Shy Typing:** only shows others that you are typing in a channel where you spoke recently, or in your voice channel, so lurking stays quiet.
- **Temp Mail:** `/tempmail` makes a throwaway email address from the free mail.tm or mail.gw service, checks its inbox, reads mail and tells you when something arrives. Ships switched off.

<!-- plugins:end -->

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
