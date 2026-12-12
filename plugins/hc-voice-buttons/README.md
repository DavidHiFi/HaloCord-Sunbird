# Voice Buttons (hc-voice-buttons)

Part of Equicord's VoiceButtons on Sunbird: quick buttons for the people in your call.

- `/voicebuttons` opens a box listing everyone else in your voice channel or call, with their
  state (speaking, muted, deafened, camera on, streaming). Each row has two buttons:
  **Open DM** opens your DM with them, and **Mute for me** / **Unmute for me** mutes them for you
  only, on this device. Nobody else hears a difference.
- Refresh re-reads the call. Names are looked up once and kept while Discord is open.
- Nothing happens until you press a button. At most 50 people are listed.

## What is missing

The buttons on the voice panel itself (Sunbird has no spot on the voice rows), server mute and
server deafen, and the original's settings. Server mute and deafen are left out because the voice
engine's "muted" mixes a server mute with the person's own, so the box can't tell what the next
press would do to someone else.

## Settings

None. Ships off.

## Sunbird builds and what is proven

Builds against the current pin. Uses the voice engine's local mute and the same DM route as Direct
Message Opener. Not yet tried in a real call.

## Tests

`rustc --edition 2024 --test plugins/hc-voice-buttons/src/logic.rs --crate-name hc_voice_buttons --out-dir target/logic && target/logic/hc_voice_buttons`
