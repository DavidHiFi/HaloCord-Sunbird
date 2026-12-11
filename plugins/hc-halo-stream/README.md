# StreamEnhancer (hc-halo-stream)

StreamEnhancer from HaloCord Yapfast, on Phoenix. Linux on x86-64 only. Off until turned on: it runs its own
native library (`native/`), and Sunbird asks "Allow Native Code" the first time.

- **Custom stream preview** (off, and the picture's path is empty at first): Phoenix
  uploads a still of a Go Live with `POST /streams/{key}/preview`, JSON `{"thumbnail":
  "data:image/jpeg;base64,..."}`. The plugin puts your picture in its place, scaled to fit 1280
  by 720 and made a JPEG (quality 92 from a JPEG, 85 from anything else). Yapfast sent a JPEG as
  it was; here every picture is decoded and made again, because the decoder fills damaged JPEG
  data with grey instead of failing. The file is read at each upload (one bounded, non-blocking
  read of a regular file), so a changed picture is picked up. If it can't be read, or the upload
  isn't the shape above, the stream's own still goes and the log says why.
- **Raise Go Live's bit rate cap** (off) and **Most video bit rate** (50 Mbit/s at first): hooks the
  engine's video send bit rate limits and lifts the most a stream may take to the cap. Only
  streams Discord already gives more than its lower default (3.5 Mbit/s) are raised, never
  lowered; with the switch off the hook, once on, passes Discord's values through.

Why native code: a wasm plugin can't read files (Sunbird's `http` grant reaches `http(s)` only),
and the bit rate limits live in the media engine's own code.

## Building

```sh
plugins/hc-halo-stream/build-native.sh        # builds the library, writes native.sha256, saves the copy
cargo hcs build hc-halo-stream && cargo hcs install hc-halo-stream
cargo +stable test --release --manifest-path plugins/hc-halo-stream/native/Cargo.toml --target-dir target/native
rustc --edition 2024 --test plugins/hc-halo-stream/src/logic.rs --crate-name hc_halo_stream --out-dir target/logic
```

## The engine map (Phoenix 2.0.100825, `libdiscord_media_core.so`)

Phoenix runs the media engine inside its own process here (`voice engine mode: in_process
(not_enrolled)` in `libdiscord.log`). It can also run it in a `discord_media` child process
(`LIBDISCORD_MEDIA_MODE=oop`, or an experiment); there, no hook in Phoenix's process reaches it.

| What | Where | Notes |
|---|---|---|
| Video send bit rate limits | media+0x46965c0 | Writes `{least 16 kbit/s, start 600 kbit/s, most}`. Most: the app's value (state +0x47a4) scaled by a helper (media+0x5041ef9) under a ceiling of 10,000,000 it is handed, else Discord's default 9,000,000 over 720 lines or 30 fps and 3,500,000 below; then held under an optional cap (+0x2d20/+0x2d28). Found in the library file (never in its live code) by `mov edx,9000000; mov esi,3500000` (unique), with the prologue, the stores and the 720-line test checked, then mapped to its live address through `/proc/self/maps`. Hooked by the plugin. |
| Encoder rate config | media+0x469b820 | Builds the encoder's own `{min, target, max}` layer (a 0x20-byte box: min +0, target +8, max +0x10): max is the app's value (+0x47a4) or the same 9,000,000 / 3,500,000 default, with no 10 Mbit/s ceiling, and is **not** raised by the hook. It hands `Vec{cap, ptr, len}` of layers to media+0x4ff8d59 (called only from here), which sums them into the encoder's rate allocation. If a stream test stays near 9 Mbit/s, the next step is a second hook on media+0x4ff8d59 that raises each layer's max before the original runs (the caller's fresh box, same thread), with the same checks and review. |
| Bit rate adjuster | media+0x467e1f0 | Logs `publication max` and `receivers' sink wants max`. |
| Stream quality in the send state | +0x4790.. | `DesktopVideoQuality { width, height (+0x4794), framerate (+0x4798), min, target, max_bitrate (+0x47a4) }`, from the app. |
| Encoder frame rate | media+0x4696bd0 | `max(framerate, 1)`, held under an optional cap (+0x4690/+0x4698). |
| Screen capture frame rate offer | media+0x47b32f0 | Offers PipeWire `max(requested, 60)` (log: `Offering max_framerate N/1 (requested M fps)`): no 60 cap here. The 60 is the app's share menu (`stream_options`: 5, 15, 30, 60 fps) and the quality it sends. |
| Camera size | media+0x58cbd70 (fit to a box, `video-capture/src/negotiate.rs:435`), media+0x58cbfb0 (format choice, `:609`) | The box and pixel count come from the app's `StreamParams { max_pixel_count, max_framerate }` (`SetLocalStreams`). |

ShadowHook leaves every page it patched writable (`rwxp`), so after any hook the library's code
shows in `/proc/self/maps` as several pieces. A locator that scans only the first `r-xp` piece, or
stops a segment at the first split, misses whatever lies past a hooked page; one that scans the
writable pieces races other plugins' hooks. Reading the file avoids both.

Frame rates above 60 and the camera above 720p30 have no hook yet: both need the app to ask for
more (its share menu list and the stream params it sends), not only an engine change.

## Sunbird builds and what is proven

- Needs Sunbird's `native` grant (Sunbird asks "Allow Native Code" once); no loader patch.
- The locator holds three short instruction signatures from Phoenix's code (10 to 14 bytes each:
  the two default rates, the function's prologue and its three stores), as Sunbird's own
  `crates/sigs` locators do. Nothing larger from Phoenix is in the repo; its unit tests use a
  made-up function built from those signatures.
  `native.sha256` pins the library: run `build-native.sh` on your machine, then rebuild the plugin.
- The locator finds the bit rate limits in Phoenix 2.0.100825's `libdiscord_media_core.so`
  (`native/tests/locate_real.rs`, which reads `HC_MEDIA_CORE` or Phoenix's install under
  `~/.local/opt` and skips when there is none).
- Loads on Sunbird 0.8.1 on Linux with no plugin errors; ships off. Not yet tried in a real Go
  Live: neither the custom preview nor the raised cap has been watched by a viewer.

## Tests

`rustc --edition 2024 --test plugins/hc-halo-stream/src/logic.rs --crate-name hc_halo_stream --out-dir target/logic && target/logic/hc_halo_stream`
