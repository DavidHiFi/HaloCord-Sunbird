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
- Mocha Look 0.2.0: sets Discord's button, list row, tick box, switch, text box, danger and scrollbar state colours, so hover, press and selected no longer show white or grey blocks. Main buttons use the button fill with a blue edge unless Solid main buttons is on. New colour boxes, a free-text box for any other Discord colour, and a Use MochaCord's colours switch as the reset.
- Mocha Look: corner roundness now defaults to 1, which leaves Sunbird's corner reshaper off. At 1.25 it drew white boxes behind buttons, see-through menu halves and offset menu layers.
