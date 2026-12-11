# StreamProof (hc-halo-stream-proof)

StreamProof from HaloCord Yapfast, on Phoenix.

- **Hide your stream's preview** (off at first): Phoenix's `POST /streams/{key}/preview`
  is dropped before it leaves, so no still of the stream is uploaded. Wins over StreamEnhancer's
  custom preview. A still already uploaded stays until the stream ends.

The rest of StreamProof is Phoenix's own, in User Settings (Phoenix's settings keys are
`streaming_show_stream_previews`, `streaming_enable_streamer_mode`, `streaming_auto_streamer_mode`
and `streamer_mode_*`; the labels below are their meaning, the on-screen wording may differ):

| HaloCord's StreamProof | On Phoenix |
|---|---|
| Hide your stream's preview | Also Voice & Video, Streaming, "Show Stream Previews" off: Phoenix then makes no still at all |
| Streamer mode: invite links hidden | Streamer Mode, "Hide Invite Links" |
| Streamer mode: profiles leave out connections and personal details | Streamer Mode, "Hide Personal Information" |
| Streamer mode: no message sounds or notifications | Streamer Mode, "Disable Sounds", "Disable Notifications" |
| "Blacken the client for viewers" (did nothing on Linux in Yapfast) | Streamer Mode, "Hide Discord window from screen capture" |
| Streamer mode "while you're live" | Not ported: turning Phoenix's Streamer Mode on runs a client command (`set_setting`) not yet known to be safe from a plugin. Its "Automatically enable" option may cover it. |
| Hide every message ("Hidden by StreamProof.") with a key, `/stream-privacy` or a shield button | Not ported: message rows are drawn by Phoenix; rewriting their text would also change what Phoenix caches. |

## Sunbird builds and what is proven

Works on stock Sunbird: it only drops one outgoing request. Loads and runs on Sunbird 0.8.1 with
Discord Phoenix 2.0.100825 on Linux with no plugin errors. Not yet tried with the switch on during a
real Go Live.

## Tests

`rustc --edition 2024 --test plugins/hc-halo-stream-proof/src/logic.rs --crate-name hc_halo_stream_proof --out-dir target/logic && target/logic/hc_halo_stream_proof`
