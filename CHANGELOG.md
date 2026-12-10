# Changelog

## Unreleased

- Dead Members: the list of who is still in each server now empties itself at 6000 entries like the other caches; it used to grow with every join and leave Discord reported.
- Notify User Changes: the names, online statuses and voice seats it remembers now empty themselves at 10000 people each. They used to keep everyone from every server, even when you watched nobody.
- Stream Deck (hc-deck): starts when Discord opens before sign-in and lists no screens; it used to crash there and the keys stayed off. The state push now sleeps until the voice state changes, sends a heartbeat every 5 s (new Heartbeat setting), and waits the retry time while the Stream Deck is closed instead of trying every 250 ms.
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
