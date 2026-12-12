# Voice Messages (hc-voice-messages)

Part of Vencord's VoiceMessages on Sunbird: send a sound file as a real Discord voice message,
the kind with a waveform and a length, without a phone.

- `/voicemessage sound:<file>` picks a WAV file, asks "Send hello.wav (0:12, 1.1 MB) here as a
  voice message?" and sends it to the open chat as you.
- The length and the waveform are worked out from the samples in the file, never guessed. The
  waveform has about ten points a second (at most 256), with the loudest point at full height.
- Only WAV files (PCM of 8, 16, 24 or 32 bits, or float) are read. An Ogg, MP3 or other file is
  refused with a plain message: reading those needs a sound decoder that is too big for a plugin.
- Discord takes no text on a voice message, so there is none.
- Cancelling the question sends nothing. If you leave the chat (or switch account) before it
  sends, nothing is sent.

## What is missing

Recording from the microphone, and the "Send Voice Message" entry on the upload button's menu.
Neither can be done without a hook into the message box, which Sunbird doesn't have.

## Settings

| Setting | Default |
|---|---|
| Ask before sending | on |

Ships off, since it sends messages as you.

## Sunbird builds and what is proven

Builds against the current pin. The send goes through `send-multipart`, with the voice message
flag (8192) and the attachment's `duration_secs` and `waveform` in the message JSON, the way the
Discord API documents them. Not yet tried with a real send, so whether Discord plays a WAV as a
voice message (its own apps record Ogg) is not confirmed.

## Tests

`rustc --edition 2024 --test plugins/hc-voice-messages/src/logic.rs --crate-name hc_voice_messages --out-dir target/logic && target/logic/hc_voice_messages`
