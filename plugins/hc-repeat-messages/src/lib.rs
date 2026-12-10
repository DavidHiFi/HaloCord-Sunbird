mod logic;

use std::cell::RefCell;

use logic::{
   Copy,
   File,
};
use sunbird::plugin::{
   discord_write::{
      Write,
      WriteMethod,
      send,
   },
   entities::Message,
   host::now,
   ui::{
      Action,
      Choice,
      MessageAction,
      add_message_action,
      toast,
   },
};

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(key = "label", title = "Menu row name", description = "What the row on the message menu says", default = "Repeat")]
   label:      String,
   #[setting(key = "listFiles", title = "List the files", description = "Add the names and links of the message's files under the text, since a plugin cannot upload them again", default = true)]
   list_files: bool,
   #[setting(key = "stickers", title = "Send the stickers", description = "Send the message's stickers again too", default = true)]
   stickers:   bool,
   #[setting(key = "mentions", title = "Ping mentions again", description = "Let mentions in the text ping people again. Off, the text keeps the mentions but nobody is pinged", default = false)]
   mentions:   bool,
   #[setting(key = "pingReply", title = "Ping on reply", description = "Ping the author when you use Repeat and reply", default = false)]
   ping_reply: bool,
}

/// The second child row, Repeat and reply.
const REPLY: u32 = 1;

/// Discord's first second, in Unix milliseconds.
const EPOCH: u64 = 1_420_070_400_000;

/// Two arrows in a loop.
const ICON: &str = "M17,17H7V14L3,18L7,22V19H19V13H17M7,7H17V10L21,6L17,2V5H5V11H7V7Z";

thread_local! {
   static ACTION: RefCell<Option<Action>> = const { RefCell::new(None) };
}

fn row(label: &str) -> Choice {
   Choice { label: label.to_owned(), icon: None, danger: false }
}

fn add_row() -> Result<(), String> {
   let label = Options::load().label.trim().to_owned();
   ACTION.set(None);
   let action = add_message_action(0, &MessageAction {
      row:         Choice {
         label:  if label.is_empty() { "Repeat".to_owned() } else { label },
         icon:   Some(sunbird::plugin::types::Icon::Svg(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#000" d="{ICON}"/></svg>"##
         ))),
         danger: false,
      },
      priority:    0,
      conditional: false,
      children:    vec![row("Repeat"), row("Repeat and reply")],
   })
   .map_err(|err| err.name().to_owned())?;
   ACTION.set(Some(action));
   Ok(())
}

/// The message's files, plus the files of any message it forwards.
fn files(message: &Message) -> Vec<File> {
   let mut out = Vec::new();
   let snapshots = message.snapshots();
   for source in std::iter::once(message).chain(snapshots.iter()) {
      for file in source.attachments() {
         if let Some(url) = file.url() {
            let name = file.filename().unwrap_or_else(|| "file".to_owned());
            out.push(File { name, url });
         }
      }
   }
   out
}

struct RepeatMessages;

#[sunbird_sdk::plugin(
   settings: Options,
   grants: [discord_write],
   description: "A message menu row that sends a message again, or sends it again as a reply",
   version: "0.1.0",
   author: "DavidHiFi",
   enabled: false,
)]
impl Plugin for RepeatMessages {
   async fn init() -> Result<(), String> {
      add_row()
   }

   async fn setting_changed(key: OptionsKey, _settings: Options) {
      if matches!(key, OptionsKey::Label)
         && let Err(err) = add_row()
      {
         toast(&format!("Repeat Messages: {err}"));
      }
   }

   async fn message_action(_tag: u32, child: Option<u32>, message: &Message) {
      let (Some(channel), Some(id)) = (message.channel(), message.id()) else {
         toast("Repeat Messages: could not tell which message this is");
         return;
      };
      let options = Options::load();
      let reply = child == Some(REPLY);
      let files = files(message);
      let mut content = message.content().unwrap_or_default();
      if content.trim().is_empty()
         && let Some(first) = message.snapshots().first()
      {
         content = first.content().unwrap_or_default();
      }
      let text = logic::text(&content, &files, options.list_files);
      let stickers: Vec<u64> = if options.stickers {
         message.sticker_items().iter().map(|item| item.id).collect()
      } else {
         Vec::new()
      };
      if text.trim().is_empty() && stickers.is_empty() {
         toast("Repeat Messages: this message has nothing to send again");
         return;
      }
      if text.chars().count() > logic::LIMIT {
         toast("Repeat Messages: the text with the file list is over 2000 characters");
         return;
      }
      let copy = Copy {
         content:  &text,
         stickers: &stickers,
         reply:    reply.then_some((channel, id)),
         ping:     reply && options.ping_reply,
         mentions: options.mentions,
         nonce:    now().saturating_sub(EPOCH) << 22,
      };
      let request = Write {
         method: WriteMethod::Post,
         path:   format!("/channels/{channel}/messages"),
         body:   Some(logic::body(&copy)),
      };
      match send(request).await {
         Ok(response) if (200..300).contains(&response.status) => {},
         Ok(response) => {
            toast(&format!("Repeat Messages: Discord refused it, HTTP {}", response.status));
         },
         Err(err) => toast(&format!("Repeat Messages: {err:?}")),
      }
   }
}
