# Big file upload enhanced (hc-big-file-upload-enhanced)

HaloCord's BigFileUploadEnhanced on Sunbird: a file too big for Discord goes to Catbox or
Litterbox instead, and its link is sent or typed for you.

- `/bigfile` asks for a file, then shows where it goes (host, keep time, size) before uploading
  when "Ask before uploading" or "Show where it goes" is on.
- After the upload the link goes into the message box of the chat you ran it in, or is sent as
  your message when "Send the link for me" is on, or is copied when the chat moved on. The link
  is also copied when "Copy the link too" is on.
- "Hide link previews" wraps the link so Discord shows no preview; uploaded images keep theirs
  unless "Keep image previews" is off.

## Limits on Sunbird

- Sunbird reads a command's file only up to 25 MB, and waits 15 s for a web request, so this
  covers files between Discord's limit and 25 MB on a fast enough connection.
- The original caught a too-big file as it was dropped into the message box. Sunbird has no hook
  there yet.

## Settings

| Setting | Default |
|---|---|
| File host | Catbox |
| Litterbox keeps files for | 72 hours |
| Ask before uploading | on |
| Show where it goes | on |
| Send the link for me | off |
| Put the link in the message box | on (off copies it) |
| Copy the link too | on |
| Hide link previews | off |
| Keep image previews | on |

Ships off.

## Tests

`rustc --edition 2024 --test plugins/hc-big-file-upload-enhanced/src/logic.rs --crate-name hc_big_file_upload_enhanced --out-dir target/logic && target/logic/hc_big_file_upload_enhanced`
