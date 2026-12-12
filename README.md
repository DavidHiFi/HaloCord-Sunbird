<div align="center">

<img src="docs/images/preview.png" alt="HaloCord for Sunbird: the Sunbird plugins page with HaloCord plugins switched on" width="100%">

# HaloCord-Sunbird

**HaloCord's plugins and the MochaCord look, made for Sunbird, the mod for Discord's new desktop app.**

<h6>
  <a href="#install">Install</a>
  ·
  <a href="#features">Features</a>
  ·
  <a href="https://discord.gg/PETWgTfS9x">Discord</a>
  ·
  <a href="https://github.com/DavidHiFi/HaloCord-Sunbird/releases">Releases</a>
</h6>

<img src="https://raw.githubusercontent.com/DavidHiFi/.github/main/assets/mocha-bar.svg" width="100%" height="6" alt="">

<br><br>

<a href="https://github.com/DavidHiFi/HaloCord-Sunbird/stargazers"><img src="https://img.shields.io/github/stars/DavidHiFi/HaloCord-Sunbird?style=for-the-badge&label=stars&colorA=313244&colorB=b4befe&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNTYgMjU2Ij48cGF0aCBkPSJNMjM1LjI0LDg0LjM4bC0yOC4wNiwyMy42OCw4LjU2LDM1LjM5YTEzLjM0LDEzLjM0LDAsMCwxLTUuMDksMTMuOTEsMTMuNTQwLDEzLjU0MCwwLDAsMS0xNSwuNjlMMTY0LDEzOWwtMzEuNjUsMTkuMDZhMTMuNTEsMTMuNTEsMCwwLDEtMTUtLjY5LDEzLjMyLDEzLjMyMCwwLDAsMS01LjEtMTMuOTFsOC41Ni0zNS4zOUw5Mi43Niw4NC4zOGExMy4zOSwxMy4zOSwwLDAsMSw3LjY2LTIzLjU4bDM2Ljk0LTIuOTIwLDE0LjIxLTMzLjY2YTEzLjUxLDEzLjUxLDAsMCwxLDI0Ljg2LDBsMTQuMjEsMzMuNjYsMzYuOTQsMi45MmExMy4zOSwxMy4zOSwwLDAsMSw3LjY2LDIzLjU4Wk04OC4xMSwxMTEuODlhOCw4LDAsMCwwLTExLjMyLDBMMTguMzQsMTcwLjM0YTgsOCwwLDAsMCwxMS4zMiwxMS4zMmw1OC40NS01OC40NUE4LDgsMCwwLDAsODguMTEsMTExLjg5Wm0tLjUsNjEuMTlMMzQuMzQsMjI2LjM0YTgsOCwwLDAsMCwxMS4zMiwxMS4zMmw1My4yNi01My4yN2E4LDgsMCwwLDAtMTEuMzEtMTEuMzFabTczLTEtNTQuMjksNTQuMjhhOCw4LDAsMCwwLDExLjMyLDExLjMyMGw1NC4yOC01NC4yOGE4LDgsMCwwLDAtMTEuMzEtMTEuMzJaIiBzdHlsZT0iZmlsbDojQ0RENkY0OyIvPjwvc3ZnPg==" alt="GitHub stars"></a>
<img src="https://img.shields.io/github/license/DavidHiFi/HaloCord-Sunbird?style=for-the-badge&label=license&colorA=313244&colorB=a6e3a1" alt="License">
<br>
<a href="https://discord.gg/PETWgTfS9x"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fdiscord.com%2Fapi%2Fv10%2Finvites%2FPETWgTfS9x%3Fwith_counts%3Dtrue&query=%24.approximate_presence_count&suffix=%20online&label=chat&style=for-the-badge&colorA=313244&color=cba6f7&logo=discord&logoColor=cdd6f4" alt="People online in the Discord server"></a>
<img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-fab387?style=for-the-badge&colorA=313244&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZmlsbD0iI0NERDZGNCIgZD0iTTMgM2g4LjV2OC41SDN6TTEyLjUgM0gyMXY4LjVoLTguNXpNMyAxMi41aDguNVYyMUgzek0xMi41IDEyLjVIMjFWMjFoLTguNXoiLz48L3N2Zz4=" alt="Platforms: Windows and Linux">

<br><br>

<p>Hundreds of small plugins for Discord's new desktop app, each one with its own settings. Anything that acts as you starts switched off.</p>

<a href="#install"><img src="https://img.shields.io/badge/in%20development-read%20the%20install%20guide-f9e2af?style=for-the-badge&colorA=313244" alt="In development: read the install guide" height="40"></a>
<a href="https://discord.gg/PETWgTfS9x"><img src="https://img.shields.io/badge/join%20the%20discord-Davey%20Jones'%20Locker-b4befe?style=for-the-badge&colorA=313244&logo=discord&logoColor=cdd6f4" alt="Join the Discord server" height="40"></a>

</div>

## Install

There's no download yet, so for now you build the plugins yourself.

1. Install [Sunbird](https://sunbird.tools) and sign in to Discord with it.
2. Install [Rust](https://rustup.rs).
3. Download this project and run `cargo hcs build` in its folder.
4. Run `cargo hcs install`. The plugins load the next time Sunbird starts.
5. Turn plugins on and change their settings in **User Settings > Sunbird Settings > Plugins**.

## Features

- Plugins from HaloCord, Vencord, Equicord and TestCord, rebuilt for Sunbird.
- The MochaCord look: Catppuccin Mocha colours on every part of Discord.
- Copy avatars, links, files, stickers and profile colours in one click.
- Voice extras like Solo Audio, Anti Move, sound meters and mute keys.
- Alerts for ghost pings, friends joining voice and moderators arriving.
- Account tools like scheduled messages, status presets and your own activity.
- Stream Deck keys for mute, deafen, camera and push to talk.
- Every label, colour and timing is a setting you can change and reset.

<details>
<summary><b>Every plugin</b></summary>

<br>

<!-- plugins:start (made by `cargo hcs readme` from each plugin's [package.metadata.hcs]; edit those, not this list) -->

### Copy things

- **Avatar Grabber:** `/avatar` gives you the full-size picture of anyone's avatar.
- **Channel Gallery:** See every picture in a channel or DM as a grid.
- **Copy File Contents:** Copies the text inside an attached text or code file.
- **Copy Media Link:** Copies the links to every picture, video and file in a message.
- **Copy Profile Colors:** Copies the two colours of someone's profile.
- **Copy Status URLs:** Copies the links behind someone's activity buttons, stream or song.
- **Copy Sticker Link:** Copies a link to a sticker's picture.
- **Copy User Mention:** Right-click someone to copy their mention.
- **Copy User URL:** Copies a link to someone's profile.
- **Decode Base64:** Decodes scrambled base64 text in a message so you can read it.
- **Download All Attachments:** Downloads every picture, video and sound in a message at once.
- **Icon Export:** `/icons` copies a list of every emoji and sticker in the server.
- **Metadata Scanner:** Shows hidden photo details, like the camera and where and when a picture was taken.
- **View Raw Variant:** Shows the full hidden details of a person, channel or server. Off at first.
- **Voice Download:** Downloads a voice message.
- **Zip Preview:** Shows what's inside a ZIP file sent in chat.

### Chat

- **7TV Emotes:** Use 7TV emotes in your messages. Off at first.
- **Add Attachments:** `/addfiles` adds a file to a message you already sent. Off at first.
- **AI Chat:** `/ai` chats with an AI, using your own key. Only you see the answers. Off at first.
- **Always Trust:** Opens links without the "Leaving Discord" popup and the suspicious file popup. Off at first. Windows only.
- **At Someone:** Typing @someone mentions a random person in the channel. Off at first.
- **Auto Zipper:** `/zip` packs files you pick into one zip and sends it to the chat. Off at first.
- **Better Formatting:** Wrap text in marks like `^^small^^`, or style selected text from a button menu.
- **Better Invites:** Shows who sent an invite and when it runs out, and lets you peek at the server first. Off at first.
- **Big File Upload:** `/bigupload` puts a file too big for Discord on Catbox or Litterbox. Off at first.
- **Bookmarks:** Save messages privately with no 50-pin limit, and find them again with `/bookmarks`.
- **Character Counter:** Shows how long your message is beside the box, turning red near the limit.
- **ChatGPT:** `/chatgpt` asks ChatGPT a question using your own key.
- **Chinese Whispers:** `/whisper` runs your text through a chain of languages for a garbled result.
- **Clip Upload:** `/clipupload` sends a video file to the chat as a Discord clip. Off at first.
- **Content Warning:** Hides messages with words you pick behind a spoiler.
- **Custom Commands:** Make your own slash commands that send a saved message. Off at first.
- **Dead Members:** Marks messages from people who have left the server.
- **Define:** `/define` looks up what a word means.
- **DM Read Receipt:** Shows Seen under your last DM once the other person writes back.
- **Embed Builder:** `/embedbuild` builds a fancy embed message and copies it for sites like Discohook.
- **Encrypted Message:** Scrambles your messages so only people with this plugin can read them. It is not real security. Off at first.
- **Export DM:** saves the open DM or channel as a web page, text, markdown, JSON or spreadsheet file.
- **Fake DMs:** Puts a message in any chat that only you can see, from yourself or anyone you name.
- **Fake Perm:** Hides a message or a person on your screen only, as if you had the power to, and it stays hidden after a restart.
- **Femboy Command:** `/femboy` posts a random safe femboy picture. Off at first.
- **Find Reply:** A Find reply row on messages that jumps to the first reply to it, so you can follow old conversations.
- **First Message Guard:** Holds your first message in a new channel until you press Enter again, so it can't go to the wrong place. Off at first.
- **Fix File Extensions:** renames files with odd endings like .mkv or .bmp before they upload, so Discord can preview them. Off at first.
- **Forward Details:** Shows where a forwarded message came from and when it was first sent.
- **Freaky:** `/freakytransform` sends your text in curly letters. Off at first.
- **Ghosted:** Shows a ghost next to people whose DMs you haven't answered.
- **GIF Collections:** Sort your GIFs into your own collections. Off at first.
- **GIF Maker:** `/gifmaker` turns pictures you pick into one looping GIF and sends it. Off at first.
- **Good Person:** Swaps slurs, insults and rude words for harmless ones, in your messages and other people's. Off at first.
- **Google That:** `/googlethat` sends a search link for what you type. Off at first.
- **Grammar Fix:** Fixes your own common typos and adds a capital and full stop when you send. Off at first.
- **Grammar:** Adds capitals and apostrophes, like "dont" to "don't", as you send. Off at first.
- **Hop On:** Opens Fortnite when someone says "hop on fortnite". You can change the game and the words. Off at first.
- **I Love Spam:** Shows messages Discord hides as likely spam.
- **ID Translater:** Turns bare ID numbers in messages into names and links you can click.
- **Invisible Chat:** Hide a secret message inside a normal one, locked with a password. Works with Vencord's InvisibleChat.
- **Invite Size Filter:** Hides invites to big servers so invites to small ones stand out. Off at first.
- **Jump to Start:** a button or `/jumptostart` takes you to the first message in a chat.
- **Jump To:** Right-click a channel, a person or a message to jump to the first or the latest message there.
- **Keep Current Channel:** Opens the channel you were in when Discord starts again or you switch accounts, each account its own. Off at first.
- **Last Active:** Right-click someone or a channel to jump to the last message they or you sent there.
- **Leet Text:** `/leet` sends your text in 1337 speak. Off at first.
- **Long Message to File:** a message too long for Discord goes out as a .txt file instead. Off at first.
- **Message Cleaner:** Deletes your own messages in a channel, newest first. Off at first.
- **Message Click Actions:** Double-click a message to reply to it, or your own to edit it.
- **Message Colors:** Shows a colour swatch next to colour codes like #FF0042.
- **Message Link Embeds:** Shows a preview of the message a Discord message link points to.
- **Message Load Timer:** Shows how long a channel took to load.
- **Message Statistics:** `/mystats` shows how many messages you send each day, week and year.
- **Message Tags:** Put private labels on messages and find them later with `/tags`.
- **Mini Games:** Play tic-tac-toe and rock, paper, scissors in DMs. Off at first.
- **More Commands:** Adds 42 fun slash commands like `/lenny`, `/rolldice` and `/uwuify`. Off at first.
- **Music Link:** `/musiclink` posts a song's link with a line for each music service it is on.
- **Native Translate:** Translates messages, and what you send if you like, using Google Translate. Off at first.
- **New User Indicator:** Marks brand new accounts next to their name.
- **No Bullet Points:** Stops lines starting with `-` or `*` turning into a bullet list.
- **No Edited Timestamp:** Hides the "(edited)" label on messages.
- **No Masked URL Paste:** Pasting a link over selected text pastes the plain link, not a hidden one.
- **No Unblock to Jump:** Jump to a message by its link, or to the message a reply answers, without unblocking anyone.
- **Normalize Links:** Turns Canary and PTB message links into normal ones that open for everyone.
- **Nyaaa:** Turns what you send into cute nya speak. Off at first.
- **Open In App:** Opens music, Steam and Discord links from a message in their own app. Off at first.
- **OpSec:** Fixes spelling, capitals and full stops in messages you send. Off at first.
- **Personify:** `/persona` rewrites what you type in a voice you describe, using an AI and your own key. Off at first.
- **Pin Icon:** Marks pinned messages with a small pin.
- **Pin Without Asking:** Pin and unpin messages without the "are you sure" box. Off at first.
- **Plus Reacts:** Type `+:emoji:` to react to the last message. More plus signs go further back. Off at first.
- **Poll Details:** Shows the votes on each poll answer before you vote.
- **Poll Maker:** `/poll` sends a numbered poll with up to ten choices. Off at first.
- **Preview Message:** See how your message will look before you send it. [How to add it](plugins/hc-preview-message/README.md).
- **Profanity Filter:** Takes words you list out of messages you send. Off at first.
- **Pronouns:** Shows people's pronouns next to their name in chat. Off at first.
- **Quick Mention:** Mention a message's author in one click.
- **Realtime Timestamps:** Shows the exact second each message was sent. Off at first.
- **Replace Google Search:** Searches a message's text on the search site you pick.
- **Reveal All Spoilers:** Uncovers every spoiler in a message at once. [How to add it](plugins/hc-reveal-all-spoilers/README.md).
- **Rich Magnet Links:** Shows the file name and size for magnet links.
- **Roblox Filter:** Blocks or censors words in your messages that break Discord's rules. Off at first.
- **Search Utility:** Search the web for a message, or reverse search its picture. Off at first.
- **Sent From My Uname:** Signs your messages with "Sent from my" and your computer's name. Off at first.
- **Ship Calc:** `/ship` gives two names a love score. Off at first.
- **Show Badges In Chat:** Shows people's Discord badges next to their name in chat. [How to add it](plugins/hc-show-badges-in-chat/README.md).
- **Show Message Embeds:** Show Embed on a message brings back the link previews Discord left out.
- **Show Roles In Chat:** Shows each person's top role, in its colour, on their messages. [How to add it](plugins/hc-show-roles-in-chat/README.md).
- **Silent Edit:** Edit a message without the "(edited)" tag. Off at first.
- **Silly Kitten:** Turns your messages into cute kitten talk :3 Off at first.
- **Slowmode Queue:** Holds messages during slowmode and sends them when the wait is over. Off at first.
- **Small Caps:** `/smallcaps` writes your message in small capitals. Off at first.
- **Song Link:** Opens a shared song in the music app you use.
- **Space Out:** `/spaceout` puts spaces between every letter. Off at first.
- **Spotify Share Commands:** `/track`, `/album` and `/artist` share what you're playing on Spotify. Off at first.
- **Starify:** `/starify` wraps your message in sparkles. Off at first.
- **Sticker Blocker:** Hides any sticker you block. [How to add it](plugins/hc-sticker-blocker/README.md).
- **Summarize AI:** `/summary` sums up a channel's recent chat with AI, using your own key. Off at first.
- **Time Alog:** `/timealog` makes your messages delete themselves after a set time. Off at first.
- **Time Mention:** `/time` turns things like "in 2 hours" or "3pm Berlin" into a timestamp everyone sees in their own time.
- **Tone Indicators:** Explains tone tags like /j or /srs under the message. Off at first.
- **Translate Premium:** Translates every message from the people you pick. Off at first.
- **Translate+:** Translates a message from its right-click menu. Off at first.
- **Trigger Warning:** Hides files and GIFs with words you pick behind a spoiler.
- **Trivia AI:** Asks an AI about a message, using your own key. Off at first.
- **Tsundere Talk:** Rewrites your messages in a tsundere voice with AI, using your own key. Off at first.
- **Unindent:** Lines up pasted code in the code blocks you send. Off at first.
- **Unit Converter:** Converts amounts in a message between metric and imperial. Off at first.
- **Universal Mention:** `/mention` finds anyone and mentions them, even if they can't see the channel.
- **VAnalyzer:** Checks the links and files in a message for scams. Off at first.
- **Vaporwave Text:** `/vaporwave` writes your message in wide letters. Off at first.
- **Vibe Check:** `/vibe` picks a random mood. Off at first.
- **Webhook Send:** Post messages through a webhook link. Off at first.
- **Wiki Lookup:** `/wiki` shows the Wikipedia summary for a topic. Off at first.
- **Word Bomb:** Finds words for word bomb games. Off at first.
- **Word Count:** Shows how many words a long message has. Off at first.
- **Yaoi:** `/yaoi` posts a random yaoi picture, only in age-restricted channels. Off at first.
- **Yuri:** `/yuri` posts a random yuri picture, only in age-restricted channels. Off at first.
- **Zero Width Sanitizer:** Removes hidden invisible characters from messages you send. Off at first.

### Voice

- **Anti Move:** When someone else moves you to another voice channel or kicks you out of voice, it takes you back to where you were. Moves you make yourself are left alone. Off at first.
- **Better User Tools:** Adds mic test and go quiet buttons beside your mute and deafen buttons. Off at first.
- **Call Preferences:** Opens streams in your call and joins calls unmuted or deafened, as you choose. Off at first.
- **Click to Unmute:** Right-click someone in a call to mute or unmute them for yourself.
- **Fake Voice:** others see you as muted, deafened or on camera while your mic, sound and camera keep working. Off at first.
- **Follow Majority:** When most of the people in your voice channel move to another channel, it moves you with them. Off at first.
- **Follow User:** Right-click someone and pick Follow to join every voice channel they go to. Off at first.
- **Halo Keybinds:** Keys that mute, deafen or leave your call even while another program is in front.
- **HaloBridge:** Lets desktop tools (a mute key, a bar mic, a voice overlay) drive Discord through a local helper.
- **HaloCord Engine:** Higher microphone quality, an equalizer and loudness guards inside Discord's voice. Linux only.
- **Random Voice:** A dice button by your name joins a random voice channel that has people in it. You can limit it to some servers and to channels of a certain size. Off at first.
- **Solo Audio:** Right-click someone in your voice channel and pick Solo to hear only them, or keep a Solo group and solo them all from a button in your account row. Pick Stop solo, or press the button again, to hear everyone. Only you hear the change.
- **Status While Active:** Changes your status while you're in voice and puts it back after. Off at first.
- **StreamEnhancer:** Your own picture as your Go Live preview, and a higher Go Live bit rate cap. Linux only. Off at first.
- **Voice Channel Log:** Keeps a list of who joined, left and moved in voice channels. Off at first.
- **Voice Channel Search:** `/vcsearch` finds voice channels across all your servers.
- **Voice Chat Utilities:** Mute, move or disconnect everyone in a voice channel at once. Off at first.
- **Voice Count:** Shows how many people are in each voice channel.
- **Voice Fake Detector:** Marks people in your voice channel who show as muted or deafened but are still talking. Off at first.
- **Voice Guards:** Fixes a stuck mute, turns your camera off when staff join, spots fake mutes. Off at first.
- **Voice Rejoin:** If Discord closes or reloads while you are in voice, it puts you back in the same channel when it starts again. Leaving on purpose is remembered too, so it won't pull you back in. Off at first.
- **Voice Server Info:** Shows where the voice server you're on is. Off at first.
- **Voice Stats:** Shows how long you've spent in voice with each person.
- **Voice VU Meters:** Shows a live sound meter beside everyone in your voice call.
- **Volume Booster:** Lets the User Volume slider in a person's menu go to 400%. Off at first, because loud voices clip.
- **Webcam Start Notifier:** Tells you when someone in your call turns their camera on or off. Off at first.

### Notifications

- **Break Reminder:** Reminds you to take a break after a while on Discord.
- **Calendar:** A monthly calendar with notes and reminders for each day.
- **Friend joins note:** Tells you when a friend joins a voice channel.
- **Ghost Ping:** Tells you when someone pings you and then deletes the message.
- **Ignore Calls:** Stops calls from people you pick from ringing. You can still join from the chat. [How to add it](plugins/hc-ignore-calls/README.md).
- **Last Online:** Shows how long ago someone went offline, in your DM list.
- **Mod alert:** Tells you when an admin or moderator joins your voice channel, and can turn your camera off when they do.
- **Mute Unmute Servers:** Mutes or unmutes every server or DM at once. Off at first.
- **Notify User Changes:** Tells you when someone changes their status, moves in voice or sends a message.
- **Ping Notifications:** Pops up a desktop alert when you're pinged or get a DM. Off at first.
- **Reaction Logger:** Tells you when someone reacts to your messages.
- **Reaction Tracker:** Counts who reacts to your messages most, shown with `/reactionstats`. Off at first.
- **Reply Ping Control:** Choose whether replies to your messages ping you. Off at first.
- **Silence Users:** Stops chosen people's mentions from pinging you. Off at first.
- **Status Bypass:** Lets chosen people, channels and servers still reach you while you're on Do Not Disturb.
- **Toast Notifications:** Pops up a small alert for new messages and friend requests.
- **Unread Count Badge:** Shows how many unread messages each channel has.
- **Voice Join Messages:** Tells you in a friend's DM when they join a voice channel.
- **Wellbeing:** Keeps track of your time on Discord and nudges you to take breaks. Off at first.

### People and servers

- **Account Panel Server Profile:** In a server, shows your nickname and picture there above your account row.
- **Better Joined Date:** Right-click someone to see the exact day and time they joined Discord.
- **Blocked List:** A searchable list of everyone you blocked.
- **Boost Counts:** Right-click a server to see who boosts it and how many times.
- **Cancel Friend Request:** Right-click someone to cancel a friend request you sent. Off at first.
- **Client Side Badges:** Shows badges you pick on your own profile. Only you can see them. Off at first.
- **Copy Server:** Copies a server's info, roles and channels, or its emoji.
- **Custom Folder Icons:** Set your own picture on any server folder.
- **Detect Block:** Guesses who has blocked you and warns when they join your voice channel. Off at first.
- **Direct Message Opener:** A button or `/opendm` opens a DM with anyone from their user ID.
- **Disguise:** Your own names for people and made-up connections on your profile, only you see them. Off at first.
- **Duplicate Category:** Copies a channel category, with its permissions if you want. Off at first.
- **Edit Channels:** rename a channel or thread so only you see the new name.
- **Event Pinner:** Brings back a server event if someone deletes or changes it. Off at first.
- **Fake Connections:** Adds made-up connections like GitHub or Steam to your own profile, only on your screen. Off at first.
- **Fake Friends:** Shows anyone as your friend or as a friend request, on your screen only. Nothing is sent. Off at first.
- **Fast Delete Channels:** Delete a channel without the "are you sure" box. Off at first.
- **Fast PFP:** Right-click a picture in chat to make it your profile picture or banner. Off at first.
- **Freeze Presence:** Freezes everyone's status so the member list stops jumping while you read it.
- **Friend Invites:** Make, see and cancel friend invite links with slash commands. Off at first.
- **Friendship Ranks:** Shows how long you've been friends with someone as a fun rank.
- **GitHub Repos:** Shows someone's public GitHub projects on their profile. Off at first.
- **I Remember You:** Keeps a list of the people you talk to, so you still have their names if you lose a server.
- **Implicit Relationships:** `/implicit` lists people you talk to a lot who aren't on your friends list.
- **In Role:** See who has a role with `/inrole`.
- **Invite Defaults:** The invite dialog's first link never expires and has no use limit. Off at first.
- **Leave All Groups:** Leaves all your group DMs at once, after asking first. Off at first.
- **More User Tags:** Owner, Admin, Staff, Mod, VC Mod or Chat Mod after member names. Off at first.
- **Mutual Group DMs:** Shows the group chats you share with someone.
- **Mutual Server Members:** Lists everyone who is in both of two servers you pick.
- **Mutual Servers:** Right-click someone to see the servers you share, with their join date and top roles.
- **No Onboarding:** Answers a server's welcome questions for you, so you get straight in. Off at first.
- **Owner Crown:** Always shows the crown next to the server owner, even in big servers.
- **People Info:** A Mod View page of what a server knows about a member. Off at first.
- **Pin DMs:** Pin people's DMs: a pin after their name and `/pinned` to open them.
- **Profile Badges:** Badges on profiles for the voice channel someone is in, a new account, the day and time the account was made, and each account they linked, which opens its page.
- **Profile Media:** Right-click someone to open or copy their avatar or banner at full size.
- **Punishment Commands:** Right-click someone to send your mod bot's mute command for them. Off at first.
- **Relationship Indicators:** Marks friends and blocked people next to their names. Off at first.
- **Role Duplication:** `/duplicaterole` copies a role, with its colour and permissions. Off at first.
- **Roles Nahuy:** `/roleoverwrites` shows every channel where a role has its own rules. Off at first.
- **Server Backup:** Back up a server's roles and channels, and rebuild them later. Off at first.
- **Server Diff:** Shows what changed in a server's channels, roles and settings since you last looked. Off at first.
- **Server Info:** Right-click a server to see facts about it.
- **Server Profiles Toolbox:** Copy, paste or reset your server profile from a server's menu. Off at first.
- **Server Pruner:** Goes through your servers one by one so you can pick which to leave. Off at first.
- **Server Search:** a search button at the top of the server list that finds and opens any server or channel.
- **Show Connections:** Shows the accounts someone has linked to Discord.
- **Show Hidden Things:** Paused invites in server tooltips, and a page of hidden and resource channels. Off at first.
- **Show Song Name:** Shows the song people listen to in place of "Spotify" under their name.
- **Song Spotlight:** Shows the songs people pick for their profile. Off at first.
- **Staff Tag:** A crown after the names of a server's owner, admins and moderators, in chat, the member list and voice channels, and a badge on their profile.
- **Streaks:** Shows a streak next to people you message every day. Off at first.
- **Timezones:** Shows people's local time next to their messages and on their profile. Off at first.
- **Typing Friends:** Shows which friends are typing right now, and where. Off at first.
- **User Flags:** `/flag` puts a coloured warning label under someone's messages. Off at first.
- **User Notes:** Notes on people with no limit, searchable with `/notes`. Off at first.

### Privacy

- **Shy Typing:** Only shows you typing where you've spoken lately, so you can lurk quietly. Off at first.
- **Streamer Mode on Go Live:** Turns Streamer Mode on while you stream and back off after. Off at first.
- **StreamProof:** A shield in the chat header that turns Streamer Mode on and off, and a switch that stops Discord from uploading a still of your Go Live as its preview.
- **Temp Mail:** `/tempmail` makes a throwaway email address and shows its inbox. Off at first.

### Account tools

These do things on your account, so most start off. Turn them on in Sunbird Settings.

- **Abbreviation:** Writes out short forms like brb and idk in full when you send. You can add your own. Off at first.
- **Animated Status:** Cycles your custom status through a list of lines you write, one every so many seconds. Off at first.
- **AntiLog Premium:** Swaps your message for harmless text before deleting it, so message loggers only keep the harmless text. Also `/silentpurgeenhanced`. Off at first.
- **Auto Vaporwave:** Sends every message in wide letters. Off at first.
- **Bring Them Along:** When you join a voice channel, moves the friends you pick in with you. Off at first.
- **Bulk Friend Remove:** Tick friends from a list and remove them all at once. Off at first.
- **Clear My Server Mute:** Undoes a server mute or deafen on you straight away, if you have the right to. Off at first.
- **Clone Emoji:** Copies a custom emoji from a message into your own server. Off at first.
- **Close All DMs:** Closes every one-to-one DM at once from a button, keeping people you pick. Off at first.
- **Custom RPC:** Shows an activity you write yourself on your profile: playing, listening, watching or competing, with your own lines, pictures, buttons and timer. Needs a Discord app ID from the developer portal. Off at first.
- **Do Not Disturb While Gaming:** Your status goes to Do Not Disturb while you play, and back after. Off at first.
- **Fake URL:** `/fakeurl` sends a link that shows one text but opens another page. Off at first.
- **Ghost Typing:** Keeps "is typing" showing under your name until you turn it off. Off at first.
- **GIF Transfer:** Saves your favourite GIFs to a file and adds them back from one. Off at first.
- **Husk:** Reacts with the husk emoji in one click. Off at first.
- **Ignore Activities:** Hides the games, music and streams you pick from your status. [How to add it](plugins/hc-ignore-activities/README.md).
- **Ingtoninator:** Adds "ington" to a word in your messages. Off at first.
- **Last.fm Rich Presence:** shows the track you scrobble on Last.fm as your Listening to status. Off at first.
- **Lyrics Status:** Shows the song lyric you're hearing in Dopamine, Spotify or TIDAL as your status. Off at first.
- **Message Burst:** Messages you send quickly in a row get added to your last message. Off at first.
- **Modes:** Save your status and theme as modes and switch between them in one click. Off at first.
- **Mute All Servers:** Mutes every server you're in at once. Off at first.
- **Navidrome RPC:** shows the song playing on your Navidrome server as your Listening to status. Off at first.
- **Pause Invites Forever:** Pause all invites to a server you run, with no end date. Off at first.
- **Performance and Caches:** `/performance` and `/caches` pages of Sunbird's and Discord's numbers. Off at first.
- **Polish Wording:** Tidies your messages as you send them, like fixing apostrophes and adding full stops. Off at first.
- **Profile Copy:** Copies someone's avatar, name, bio and colours onto your profile. Undo puts yours back. Off at first.
- **Profile Sets:** Save your profile as a set and switch back to it later. Off at first.
- **Purge DMs:** Deletes every message you sent in a DM with someone. Off at first.
- **Quest Completer:** finishes the Discord quests you accept for you, from videos to games, and plays a sound when each one is ready to claim. Off at first.
- **Quick Msg:** `/quickmsg` sends a message that deletes itself after a while. Off at first.
- **Quick React:** Your own quick list of emoji to react with from a message's right-click menu. Off at first.
- **Repeat Messages:** Sends a message again, or as a reply to the original. Off at first.
- **Save Favorite GIFs:** Copies the links to all your favourite GIFs. Off at first.
- **Scheduled Messages:** Write a message now and have it sent later. Off at first.
- **Sed Enhanced:** Fix your last message by sending `s/old/new/`. Off at first.
- **Self Destruct:** A button that makes your messages delete themselves after a set time. Off at first.
- **Signature:** Adds your signature to the end of your messages. Off at first.
- **Split Large Messages:** Sends a message that's too long as several smaller ones. Off at first.
- **Spotify Activity Toggle:** A button that shows or hides your Spotify on your profile. Off at first.
- **Spotify Controls:** A small Spotify player above your account panel. Off at first.
- **Status Presets:** Save custom statuses and switch back to one in a click. Off at first.
- **Talk In Reverse:** Sends your messages backwards. Off at first.
- **Testfetch:** `/testfetch` shows a card about your setup, handy for bug reports. Off at first.
- **Text Commands:** `/clap`, `/bold` and `/annoil` change your text before it's sent. Off at first.
- **Versions:** `/versions` shows which Sunbird version you run, for bug reports.
- **Wakatime:** Tracks your time on Discord in WakaTime. Off at first.
- **Write Upper Case:** Starts every sentence you send with a capital letter. Off at first.

### Look

- **Auto Theme Switcher:** Switches between your light and dark theme by the time of day.
- **Channel Badges:** Coloured tags on channels showing what kind they are, like Voice, Forum or NSFW.
- **Custom App Icons:** Changes Discord's taskbar icon on Windows to a PNG of your own, with up to 10 kept to switch between.
- **Custom User Colors:** Marks anyone with a colour you pick from their menu, after their name in lists and chat.
- **IRC Colors:** Gives everyone their own name colour, like an old IRC chat. [How to add it](plugins/hc-irc-colors/README.md).
- **Mocha Look:** MochaCord's Catppuccin Mocha colours on every part of Discord, so nothing flashes white.
- **No Typing Animation:** The three dots that show someone is typing stay still instead of bouncing.
- **Plain Folder Icon:** Shows a plain folder picture on server folders instead of four tiny icons.
- **Plugins Shortcut:** A button above your name that opens the Sunbird plugin list in one click.
- **Quick Theme Switcher:** Flick between your themes with a shortcut or `/theme`. Off at first.
- **Restart Button:** A button in the top corner that restarts Discord.
- **Top Bar:** A small bar with a clock, the date and your ping. Off at first.
- **USRBG:** Shows someone's USRBG banner on their profile, so anyone can have a banner without Nitro.

### Stream Deck

- **Stream Deck Keys:** Makes HaloCord's Stream Deck keys work with Sunbird: mute, deafen, camera, screen share, push to talk, leave call and the fake voice switches. [Setup guide](streamdeck/README.md).

<!-- plugins:end -->

</details>

> [!NOTE]
> Still being built. More plugins arrive most days, and what's next is in the [port plan](docs/port-plan.md).

> [!IMPORTANT]
> Stereo. HaloCord's stereo sound is on its way. Its settings will sit in Discord's Voice & Video page.

> [!WARNING]
> Sunbird and these plugins change how Discord works, which breaks Discord's rules. Use them at your own risk.

<details>
<summary><b>Build from source</b></summary>

<br>

You need Rust, installed with `rustup`. The right Rust version installs itself on the first build, and the first build also fetches two small tools into `.tools/`.

```sh
cargo hcs build            # every plugin, packed into dist/
cargo hcs build --dev      # keeps panic messages, for debugging
cargo hcs build hc-mocha-look
cargo hcs install          # load or copy into Sunbird
cargo hcs status           # is Sunbird's developer shell up?
cargo test                 # the shared plugin logic
```

`cargo test` runs without Discord.

</details>

## Contributing

Bug reports with Sunbird's log, ideas for plugins to bring across, and pull requests all help.

<a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/how%20to-contribute-f5c2e7?style=for-the-badge&colorA=313244&logo=github&logoColor=cdd6f4" alt="How to contribute" height="32"></a>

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
- **Contributors:** [SickoHours](https://github.com/SickoHours), [Zak](https://github.com/ZakJavaScript), [Kurtzon](https://github.com/kurtzonaudio), [Biszare](https://github.com/Biszare) and [sirseags-dev](https://github.com/sirseags-dev). Who does what is in [CONTRIBUTORS.md](CONTRIBUTORS.md).
- **AI coding agents:** [Claude Code](https://github.com/anthropics/claude-code)

<p>
  <a href="https://github.com/DavidHiFi"><img src="https://github.com/DavidHiFi.png?size=96" width="48" height="48" alt="DavidHiFi" title="DavidHiFi"></a>
  <a href="https://github.com/SickoHours"><img src="https://github.com/SickoHours.png?size=96" width="48" height="48" alt="SickoHours" title="SickoHours"></a>
  <a href="https://github.com/ZakJavaScript"><img src="https://github.com/ZakJavaScript.png?size=96" width="48" height="48" alt="Zak" title="Zak"></a>
  <a href="https://github.com/kurtzonaudio"><img src="https://github.com/kurtzonaudio.png?size=96" width="48" height="48" alt="Kurtzon" title="Kurtzon"></a>
  <a href="https://github.com/Biszare"><img src="https://github.com/Biszare.png?size=96" width="48" height="48" alt="Biszare" title="Biszare"></a>
  <a href="https://github.com/sirseags-dev"><img src="https://github.com/sirseags-dev.png?size=96" width="48" height="48" alt="sirseags-dev" title="sirseags-dev"></a>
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

Most of the code was written with AI coding agents (Claude Code), with the team steering and testing. Account tools act as you, like sending or deleting messages, and a few plugins look things up on other sites only when you use them.

<div align="center">

<br>

<img src="https://raw.githubusercontent.com/DavidHiFi/.github/main/assets/mocha-bar.svg" width="100%" height="6" alt="">

<sub>Made by <a href="https://github.com/DavidHiFi">DavidHiFi</a> · <a href="LICENSE">EUPL-1.2</a> · Not affiliated with Discord Inc. or the Sunbird project. Needs Sunbird and a Discord account.</sub>

</div>
