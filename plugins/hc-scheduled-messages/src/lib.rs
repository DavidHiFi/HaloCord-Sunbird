//! Scheduled Messages: write a message now and have it sent later.
//!
//! Equicord's version adds a chat bar button and a time picker, keeps files to upload later, and
//! shows a grey copy of each waiting message in the chat. Here `/schedule send` or a word at the
//! start of the message ("!later 10m hello") sets one up, `/schedule list` shows what is waiting,
//! and a check every few seconds sends what is due. Files and the grey copies are left out, since
//! a plugin cannot upload files or draw fake messages. Ships switched off because it sends
//! messages as you.

mod logic;

use std::{
   cell::RefCell,
   collections::VecDeque,
};

use exports::sunbird::plugin::messages_handler::Verdict;
use logic::Item;
use sunbird::plugin::{
   commands::{
      Branch,
      Command,
      CommandOption,
      CommandShape,
      Invocation,
      OptionKind,
      OptionValue,
      Outcome,
      Subcommand,
      declare_command,
   },
   discord_write::{
      Write,
      WriteMethod,
      send,
   },
   host::{
      defer,
      local_offset,
      now,
      sleep,
   },
   json::Value,
   messages::{
      SendHook,
      hook_send,
   },
   storage,
   types::Place,
   ui::toast,
};

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(key = "commandName", title = "Command name", description = "The slash command's name. It has send, list, cancel and clear under it", default = "schedule")]
   command:     String,
   #[setting(key = "prefix", title = "Message start word", description = "Start a message with this word, a time and the text, such as \"!later 10m hello\", to schedule it instead of sending it. Leave empty to turn this off", default = "!later")]
   prefix:      String,
   #[setting(key = "maxMessagesPerMinute", title = "Most messages a minute", description = "How many waiting messages can go out in one minute, to stay clear of Discord's limits", default = 3.0)]
   per_minute:  f64,
   #[setting(key = "checkIntervalSeconds", title = "Check every (seconds)", description = "How often to look for messages that are due", default = 10.0)]
   interval:    f64,
   #[setting(key = "sendLate", title = "Send late messages", description = "Send messages that came due while Discord was closed. Off, they are dropped with a note", default = true)]
   send_late:   bool,
   #[setting(key = "lateMinutes", title = "Late by more than (minutes)", description = "A message this late counts as missed for the setting above", default = 5.0)]
   late:        f64,
   #[setting(key = "retries", title = "Tries before giving up", description = "How many times to try a message Discord refuses before dropping it", default = 3.0)]
   retries:     f64,
   #[setting(key = "showNotifications", title = "Show notes", description = "Show a note when a message is scheduled, sent or dropped", default = true)]
   notes:       bool,
}

const QUEUE: &str = "queue";

/// Tags.
const COMMAND: u32 = 1;
const PREFIX: u32 = 2;
const TICK: u32 = 3;

/// Discord's first second, in Unix milliseconds.
const EPOCH: u64 = 1_420_070_400_000;

#[derive(Default)]
struct State {
   command: Option<Command>,
   hook:    Option<SendHook>,
   /// When recent messages went out, for the per-minute limit.
   sent:    VecDeque<u64>,
   /// Whether this run has looked for messages missed while closed.
   started: bool,
}

thread_local! {
   static STATE: RefCell<State> = RefCell::new(State::default());
}

fn load() -> Vec<Item> {
   let Some(json) = storage::get(QUEUE).and_then(|text| Value::parse(&text)) else {
      return Vec::new();
   };
   json
      .items()
      .iter()
      .filter_map(|row| {
         Some(Item {
            id:      u32::try_from(row.get("id")?.unsigned()?).ok()?,
            channel: row.get("channel")?.text()?.parse().ok()?,
            at:      row.get("at")?.unsigned()?,
            text:    row.get("text")?.text()?,
            tries:   row
               .get("tries")
               .and_then(|tries| tries.unsigned())
               .and_then(|tries| u8::try_from(tries).ok())
               .unwrap_or(0),
         })
      })
      .collect()
}

fn save(items: &[Item]) {
   if items.is_empty() {
      storage::delete(QUEUE);
   } else if let Err(err) = storage::set(QUEUE, &logic::encode(items)) {
      toast(&format!("Scheduled Messages: could not save the list ({err:?})"));
   }
}

/// A number setting as a whole number kept within `low..=high`.
fn whole(value: f64, low: u64, high: u64) -> u64 {
   if !value.is_finite() {
      return low;
   }
   #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
   let value = value.round().max(0.0) as u64;
   value.clamp(low, high)
}

fn note(text: &str) {
   if Options::load().notes {
      toast(text);
   }
}

fn offset() -> i64 {
   i64::from(local_offset(now()).unwrap_or(0))
}

fn text_option(name: &str, description: &str) -> CommandOption {
   CommandOption {
      name: name.to_owned(),
      description: description.to_owned(),
      kind: OptionKind::Text,
      required: true,
      ..Default::default()
   }
}

fn declare() -> Result<(), String> {
   let name = Options::load().command.trim().to_lowercase();
   STATE.with_borrow_mut(|state| state.command = None);
   if name.is_empty() {
      return Ok(());
   }
   let branch = |name: &str, description: &str, options: Vec<CommandOption>| {
      Branch::Subcommand(Subcommand {
         name: name.to_owned(),
         description: description.to_owned(),
         options,
      })
   };
   let number = CommandOption {
      name: "number".to_owned(),
      description: "The number from the list".to_owned(),
      kind: OptionKind::Integer,
      required: true,
      min_value: Some(1.0),
      ..Default::default()
   };
   let shape = CommandShape::Subcommands(vec![
      branch("send", "Send a message here later", vec![
         text_option("message", "What to send"),
         text_option("when", "When: 10m, 1h 30m, 5:30pm or tomorrow 9:00"),
      ]),
      branch("list", "Show the messages waiting to be sent", vec![]),
      branch("cancel", "Stop a waiting message from being sent", vec![number]),
      branch("clear", "Stop every waiting message", vec![]),
   ]);
   let command = declare_command(COMMAND, &name, "Send messages later", None, &shape)
      .map_err(|err| format!("could not add /{name} ({err:?})"))?;
   STATE.with_borrow_mut(|state| state.command = Some(command));
   Ok(())
}

fn hook() {
   let want = !Options::load().prefix.trim().is_empty();
   STATE.with_borrow_mut(|state| {
      if want && state.hook.is_none() {
         state.hook = Some(hook_send(PREFIX));
      } else if !want {
         state.hook = None;
      }
   });
}

fn argument<'a>(invocation: &'a Invocation, name: &str) -> Option<&'a OptionValue> {
   invocation.arguments.iter().find(|arg| arg.name == name).map(|arg| &arg.value)
}

/// Adds a message and gives back its number.
fn add(channel: u64, at: u64, text: String) -> u32 {
   let mut items = load();
   let id = logic::next_id(&items);
   items.push(Item { id, channel, at, text, tries: 0 });
   save(&items);
   id
}

fn command(invocation: &Invocation, place: &Place) -> String {
   let what = invocation.path.last().map(String::as_str).unwrap_or_default();
   match what {
      "send" => {
         let Some(channel) = place.channel else {
            return "Open a channel first".to_owned();
         };
         let text = match argument(invocation, "message") {
            Some(OptionValue::Text(text)) if !text.trim().is_empty() => text.clone(),
            _ => return "Give a message to send".to_owned(),
         };
         if text.chars().count() > 2000 {
            return "That message is over 2000 characters".to_owned();
         }
         let when = match argument(invocation, "when") {
            Some(OptionValue::Text(text)) => text.clone(),
            _ => String::new(),
         };
         match logic::when(&when, now(), offset()) {
            Ok(at) => {
               let id = add(channel, at, text);
               let secs = at / 1000;
               format!("Message `#{id}` will be sent <t:{secs}:R>, at <t:{secs}:f>")
            },
            Err(err) => format!("Not scheduled: {err}"),
         }
      },
      "list" => logic::list(&load()),
      "cancel" => {
         let number = match argument(invocation, "number") {
            Some(OptionValue::Integer(number)) => *number,
            #[allow(clippy::cast_possible_truncation)]
            Some(OptionValue::Number(number)) if number.is_finite() => *number as i64,
            _ => 0,
         };
         let mut items = load();
         let before = items.len();
         items.retain(|item| i64::from(item.id) != number);
         if items.len() == before {
            return format!("No waiting message is numbered {number}");
         }
         save(&items);
         format!("Message `#{number}` will not be sent")
      },
      "clear" => {
         let count = load().len();
         save(&[]);
         match count {
            0 => "No messages were waiting".to_owned(),
            1 => "Stopped 1 waiting message".to_owned(),
            n => format!("Stopped {n} waiting messages"),
         }
      },
      _ => String::new(),
   }
}

/// Sends what is due, keeping within the per-minute limit.
async fn check() {
   let options = Options::load();
   let time = now();
   let mut items = load();
   if items.is_empty() {
      return;
   }
   let first = STATE.with_borrow_mut(|state| !std::mem::replace(&mut state.started, true));
   if first && !options.send_late {
      let late = whole(options.late, 1, 1440) * 60_000;
      let before = items.len();
      items.retain(|item| item.at + late > time);
      let dropped = before - items.len();
      if dropped > 0 {
         save(&items);
         note(&format!("Scheduled Messages: dropped {dropped} message(s) missed while closed"));
      }
   }
   let room = STATE.with_borrow_mut(|state| {
      while state.sent.front().is_some_and(|at| at + 60_000 <= time) {
         state.sent.pop_front();
      }
      usize::try_from(whole(options.per_minute, 1, 10)).unwrap_or(3).saturating_sub(state.sent.len())
   });
   let retries = u8::try_from(whole(options.retries, 1, 10)).unwrap_or(3);
   for id in logic::due(&items, time, room) {
      let Some(item) = items.iter().find(|item| item.id == id).cloned() else { continue };
      let request = Write {
         method: WriteMethod::Post,
         path:   format!("/channels/{}/messages", item.channel),
         body:   Some(logic::body(&item.text, now().saturating_sub(EPOCH) << 22)),
      };
      let failure = match send(request).await {
         Ok(response) if (200..300).contains(&response.status) => None,
         Ok(response) => Some(format!("HTTP {}", response.status)),
         Err(err) => Some(format!("{err:?}")),
      };
      STATE.with_borrow_mut(|state| state.sent.push_back(now()));
      // Read again: a command may have changed the list while the send was out.
      items = load();
      match failure {
         None => {
            items.retain(|item| item.id != id);
            note(&format!("Scheduled Messages: sent `#{id}`"));
         },
         Some(err) => {
            if let Some(entry) = items.iter_mut().find(|item| item.id == id) {
               entry.tries = entry.tries.saturating_add(1);
               if entry.tries >= retries {
                  items.retain(|item| item.id != id);
                  note(&format!("Scheduled Messages: gave up on `#{id}` ({err})"));
               }
            }
         },
      }
      save(&items);
   }
}

struct ScheduledMessages;

#[sunbird_sdk::plugin(
   settings: Options,
   grants: [discord_write, messages],
   description: "Write a message now and have it sent later, with /schedule or a start word",
   version: "0.1.0",
   author: "DavidHiFi",
   enabled: false,
)]
impl Plugin for ScheduledMessages {
   async fn init() -> Result<(), String> {
      hook();
      defer(TICK, 0);
      declare()
   }

   async fn deferred(tag: u32, _id: u64) {
      if tag != TICK {
         return;
      }
      let seconds = u32::try_from(whole(Options::load().interval, 5, 300)).unwrap_or(10);
      sleep(seconds * 1000).await;
      check().await;
      defer(TICK, 0);
   }

   async fn setting_changed(key: OptionsKey, _settings: Options) {
      match key {
         OptionsKey::Command => {
            if let Err(err) = declare() {
               toast(&format!("Scheduled Messages: {err}"));
            }
         },
         OptionsKey::Prefix => hook(),
         _ => {},
      }
   }

   async fn invoked(tag: u32, invocation: Invocation, place: Place) -> Outcome {
      if tag != COMMAND {
         return Outcome::None;
      }
      let answer = command(&invocation, &place);
      if answer.is_empty() { Outcome::None } else { Outcome::Reply(answer) }
   }

   fn send(tag: u32, text: String, place: Place) -> Verdict {
      if tag != PREFIX {
         return Verdict::Keep;
      }
      let prefix = Options::load().prefix.trim().to_owned();
      let Some(rest) = text.trim_start().strip_prefix(prefix.as_str()) else {
         return Verdict::Keep;
      };
      if prefix.is_empty() || !rest.starts_with(char::is_whitespace) {
         return Verdict::Keep;
      }
      let Some(channel) = place.channel else { return Verdict::Keep };
      match logic::split(rest, now(), offset()) {
         Some((at, message)) => {
            let time = now();
            let id = add(channel, at, message);
            let wait = logic::from_now(at, time);
            note(&format!("Scheduled Messages: #{id} will be sent {wait}"));
            Verdict::Drop
         },
         None => {
            toast(&format!(
               "Scheduled Messages: not sent. Write {prefix}, a time such as 10m or 5:30pm, then \
                the message"
            ));
            Verdict::Drop
         },
      }
   }
}
