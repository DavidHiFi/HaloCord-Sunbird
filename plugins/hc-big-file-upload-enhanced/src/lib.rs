mod logic;

use std::cell::RefCell;

use logic::Host;
use sunbird::plugin::{
   commands::{
      Command,
      CommandOption,
      CommandShape,
      Invocation,
      OptionKind,
      OptionValue,
      Outcome,
      declare_command,
   },
   host::now,
   http::{
      Method,
      Request,
      fetch,
   },
   log::{
      Level,
      write,
   },
   types::Place,
   ui::{
      Choice,
      choose,
      copy,
      current_place,
      insert_composer,
      toast,
   },
};

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Choice)]
enum FileHost {
   #[choice(value = "catbox", label = "Catbox (kept for good, up to 200 MB)")]
   Catbox,
   #[choice(value = "litterbox", label = "Litterbox (kept for a while, up to 1 GB)")]
   Litterbox,
}

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Choice)]
enum Keep {
   #[choice(value = "1h", label = "1 hour")]
   Hour,
   #[choice(value = "12h", label = "12 hours")]
   HalfDay,
   #[choice(value = "24h", label = "24 hours")]
   Day,
   #[choice(value = "72h", label = "72 hours")]
   ThreeDays,
}

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "host",
      title = "File host",
      description = "Where /bigfile sends files. Anyone with the link can download them",
      default = FileHost::Catbox
   )]
   host:            FileHost,
   #[setting(
      key = "litterboxTime",
      title = "Litterbox keeps files for",
      description = "How long Litterbox keeps a file before deleting it",
      default = Keep::ThreeDays
   )]
   keep:            Keep,
   #[setting(
      key = "askFirst",
      title = "Ask before uploading",
      description = "Show a yes or no box naming the file and the host first",
      default = true
   )]
   ask_first:       bool,
   #[setting(
      key = "previewDetails",
      title = "Show where it goes",
      description = "Say the host, the keep time and the size in that box",
      default = true
   )]
   preview_details: bool,
   #[setting(
      key = "autoSend",
      title = "Send the link for me",
      description = "Send the link as your own message instead of putting it in the message box",
      default = false
   )]
   auto_send:       bool,
   #[setting(
      key = "putInBox",
      title = "Put the link in the message box",
      description = "Off, the link is copied instead",
      default = true
   )]
   put_in_box:      bool,
   #[setting(
      key = "copyLink",
      title = "Copy the link too",
      description = "Always keep the link on the clipboard",
      default = true
   )]
   copy_link:       bool,
   #[setting(
      key = "wrapLinks",
      title = "Hide link previews",
      description = "Wrap the link so Discord shows no preview of the file",
      default = false
   )]
   wrap_links:      bool,
   #[setting(
      key = "imagePreviews",
      title = "Keep image previews",
      description = "Uploaded images still show their preview when previews are hidden",
      default = true
   )]
   image_previews:  bool,
}

thread_local! {
   static COMMAND: RefCell<Option<Command>> = const { RefCell::new(None) };
   static BUSY: RefCell<bool> = const { RefCell::new(false) };
}

fn log(text: &str) {
   write(Level::Warn, &format!("big-file-upload-enhanced: {text}"));
}

fn host(options: &Options) -> Host {
   match options.host {
      FileHost::Catbox => Host::Catbox,
      FileHost::Litterbox => Host::Litterbox(match options.keep {
         Keep::Hour => "1h",
         Keep::HalfDay => "12h",
         Keep::Day => "24h",
         Keep::ThreeDays => "72h",
      }),
   }
}

fn declare() -> Result<(), String> {
   let options = vec![CommandOption {
      name: "file".to_owned(),
      description: "The file to upload (Sunbird reads files up to 25 MB)".to_owned(),
      kind: OptionKind::Attachment,
      required: true,
      ..Default::default()
   }];
   let command = declare_command(
      0,
      "bigfile",
      "Upload a file too big for Discord to a file host and get its link",
      None,
      &CommandShape::Options(options),
   )
   .map_err(|err| format!("/bigfile: {err:?}"))?;
   COMMAND.set(Some(command));
   Ok(())
}

async fn confirm(options: &Options, host: Host, filename: &str, bytes: usize) -> bool {
   let text = if options.preview_details {
      logic::summary(host, filename, bytes as u64)
   } else {
      format!("Upload {filename} to {}?", host.name())
   };
   let choices = vec![
      Choice {
         label: "Upload".to_owned(),
         icon: None,
         danger: false,
      },
      Choice {
         label: "Cancel".to_owned(),
         icon: None,
         danger: false,
      },
   ];
   choose(Some("Big file upload".to_owned()), Some(text), choices).await == Some(0)
}

async fn upload(invocation: Invocation, place: Place) -> Result<Outcome, String> {
   let options = Options::load();
   let host = host(&options);
   let file = invocation
      .arguments
      .into_iter()
      .find_map(|argument| match argument.value {
         OptionValue::Attachment(file) => Some(file),
         _ => None,
      })
      .ok_or("no file was picked")?;
   if file.bytes.len() as u64 > host.limit() {
      return Err(format!("{} takes files up to {}", host.name(), logic::size(host.limit())));
   }
   if (options.ask_first || options.preview_details) && !confirm(&options, host, &file.filename, file.bytes.len()).await {
      toast("Nothing was uploaded.");
      return Ok(Outcome::None);
   }
   toast(&format!("Uploading {} to {}...", file.filename, host.name()));
   let (boundary, body) = logic::form(host, &file.filename, &file.content_type, &file.bytes, now());
   let request = Request {
      method:  Method::Post,
      url:     host.url().to_owned(),
      headers: vec![("Content-Type".to_owned(), format!("multipart/form-data; boundary={boundary}"))],
      body:    Some(body),
   };
   let response = fetch(request).await.map_err(|err| match err {
      sunbird::plugin::http::FetchError::Timeout => format!("{} took too long (Sunbird waits 15 s)", host.name()),
      other => format!("the upload failed ({other:?})"),
   })?;
   let link = logic::link(host, response.status, &response.body)?;
   let text = logic::link_text(&link, &file.content_type, options.wrap_links, options.image_previews);
   if options.copy_link {
      copy(&link);
   }
   // Only into the chat it was asked from: a link typed into another chat could end up sent there.
   let same_chat = place.channel.is_some() && current_place().channel == place.channel;
   if options.auto_send && same_chat {
      return Ok(Outcome::Send(text));
   }
   if options.put_in_box && same_chat && insert_composer(&format!("{text} ")).is_ok() {
      toast(&format!("{} is on {}; its link is in your message box.", file.filename, host.name()));
   } else {
      copy(&link);
      toast(&format!("{} is on {}; its link is copied.", file.filename, host.name()));
   }
   Ok(Outcome::None)
}

struct BigFileUploadEnhanced;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [http],
   enabled: false,
   warning: "/bigfile sends the file you pick to Catbox or Litterbox, where anyone with the link can download it",
   description: "Big file upload enhanced: /bigfile puts a file too big for Discord on a file host, then sends or copies its link",
   version: "0.1.0",
   author: "Halo",
)]
impl Plugin for BigFileUploadEnhanced {
   async fn init() -> Result<(), String> {
      declare()
   }

   async fn invoked(_tag: u32, invocation: Invocation, place: Place) -> Outcome {
      if BUSY.replace(true) {
         return Outcome::Reply("Still uploading the last file; try again when it's done.".to_owned());
      }
      let result = upload(invocation, place).await;
      BUSY.set(false);
      match result {
         Ok(Outcome::Send(text)) => Outcome::Send(text),
         Ok(_) => Outcome::None,
         // A toast, since Sunbird stops waiting for a command's answer after 10 s.
         Err(reason) => {
            log(&reason);
            toast(&format!("Couldn't upload the file: {reason}"));
            Outcome::None
         },
      }
   }
}
