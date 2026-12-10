# Changelog

## Unreleased

- First plugins for Sunbird: Copy User Mention, Copy User URL, Copy Media Link, Copy Sticker Link, Quick Mention and Mocha Look.
- `cargo hcs` builds, packs and installs the plugins without opening a window.
- Shared logic in `crates/hcs-logic`, with tests.
- Copy File Contents: ported from HaloCord's CopyFileContents.
- Copy Profile Colors: ported from HaloCord's CopyProfileColors.
- Voice Download: ported from HaloCord's VoiceDownload.
- New User Indicator: ported from HaloCord's NewUserIndicator.
- Normalize Links: ported from HaloCord's NormalizeMessageLinks.
- Forward Details: ported from HaloCord's BetterForwardMeta.
- Dead Members: ported from HaloCord's DeadMembers.
- Message Load Timer: ported from HaloCord's MessageFetchTimer.
- Song Link: ported from HaloCord's SongLink.
- Voice Count: ported from HaloCord's VoiceCount.
- Reaction Logger: ported from HaloCord's ReactionLogger.
- Toast Notifications: ported from HaloCord's ToastNotifications.
- Notify User Changes: ported from HaloCord's NotifyUserChanges.
- Last Online: ported from HaloCord's LastOnline.
- Boost Counts: ported from HaloCord's BoostCounts.
- Blocked List: ported from HaloCord's BetterBlockedUsers.
- Zero Width Sanitizer: ported from TestCord's ZeroWidthSanitizer.
- Small Caps: ported from TestCord's SmallCaps.
- Space Out: ported from TestCord's SpaceOut.
- Starify: ported from TestCord's Starify.
- Vaporwave Text: ported from TestCord's VaporwaveText.
- Vibe Check: ported from TestCord's VibeCheck.
- Ship Calc: ported from TestCord's ShipCalc.
- Wiki Lookup: ported from TestCord's WikiLookup.
- Restart Button: ported from HaloCord's RestartButton.
- Sent From My Uname: ported from TestCord's SentFromMyUname. Sunbird cannot read uname or a user agent, so the automatic signature names Sunbird and the system instead.
- Roblox Filter: ported from TestCord's RobloxFilter. Holding Shift to override is now an override word, and the AutoMod word check holds the message back with a note in place of a confirm box.
- Role Duplication: copy a role in this server or into another with `/duplicaterole`. Off by default, because it changes the server.
- View Raw Variant: view or copy the raw data of a person, channel or server from its right-click menu.
- Roles Nahuy: see where a role has its own channel rules with `/roleoverwrites`.
- User Flags: label people with /flag; the label shows under their messages.
- Relationship Indicators: friend and blocked icons after names.
- User Notes: unlimited notes on people, with search and import from Discord's notes.
