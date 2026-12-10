//! Reply Ping Control: decides yourself whether replies to your messages ping you.
//!
//! Equicord changed the mentions on each incoming message before Discord stored it. This does
//! the same to MESSAGE_CREATE as it arrives: a reply to you from someone else gets you added to
//! or taken out of its mentions, by the always setting and the two ID lists.

mod logic;

use std::cell::RefCell;

use exports::sunbird::plugin::rewrite_handler;
use sunbird::plugin::{
   gateway::{
      Filter,
      Payload,
      Subscription,
   },
   host::current_user,
   json::{
      Kind,
      Value,
   },
   log::{
      Level,
      write,
   },
   rewrite::{
      intercept,
      set_raw_json,
   },
};
use sunbird_sdk::Event;

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "alwaysPingOnReply",
      title = "Always ping me on replies",
      description = "Every reply to your messages pings you, even when the person turned the ping \
                     off",
      default = false
   )]
   always:    bool,
   #[setting(
      key = "replyPingWhitelist",
      title = "Always ping from",
      description = "User IDs, split by commas, whose replies always ping you",
      default = ""
   )]
   whitelist: String,
   #[setting(
      key = "replyPingBlacklist",
      title = "Never ping from",
      description = "User IDs, split by commas, whose replies never ping you. Wins over the rest",
      default = ""
   )]
   blacklist: String,
}

thread_local! {
   static HOOK: RefCell<Option<Subscription>> = const { RefCell::new(None) };
}

fn id_of(value: Option<Value>) -> Option<String> {
   let value = value?;
   match value.kind() {
      Kind::Text => value.text(),
      Kind::Number => value.unsigned().map(|id| id.to_string()),
      _ => None,
   }
}

/// Puts you in or out of `message`'s mentions as the settings say. True when it changed.
fn adjust(message: &Value, me: &str) -> bool {
   let Some(author) = id_of(message.get("author").and_then(|a| a.get("id"))) else {
      return false;
   };
   let Some(replied) = message.get("referenced_message").filter(|v| v.kind() == Kind::Object)
   else {
      return false;
   };
   let Some(replied_author) = replied.get("author") else {
      return false;
   };
   let Some(replied_id) = id_of(replied_author.get("id")) else {
      return false;
   };
   let options = Options::load();
   let rules = logic::Rules {
      always:    options.always,
      whitelist: logic::ids(&options.whitelist),
      blacklist: logic::ids(&options.blacklist),
   };
   let Some(want) = logic::wanted(me, &author, &replied_id, &rules) else {
      return false;
   };
   let mentions = message.get("mentions").map(|m| m.items()).unwrap_or_default();
   let has = mentions.iter().any(|m| id_of(m.get("id")).as_deref() == Some(me));
   if want == has {
      return false;
   }
   let mut kept: Vec<String> = mentions
      .iter()
      .filter(|m| id_of(m.get("id")).as_deref() != Some(me))
      .map(Value::to_text)
      .collect();
   if want {
      // The replied-to message's author is you, so it is a full user object Discord accepts.
      kept.push(replied_author.to_text());
   }
   message.set("mentions", &format!("[{}]", kept.join(",")))
}

struct ReplyPingControl;

#[sunbird_sdk::plugin(
   settings: Options,
   grants: [rewrite],
   description: "Choose whether replies to your messages ping you, with always and never lists",
   version: "0.1.0",
   author: "DavidHiFi",
)]
impl Plugin for ReplyPingControl {
   async fn init() -> Result<(), String> {
      let all = Filter {
         channel: None,
         guild:   None,
         author:  None,
      };
      HOOK.set(Some(intercept(0, Event::MessageCreate.name(), all)?));
      Ok(())
   }

   fn rewrite(_tag: u32, payload: &Payload) -> rewrite_handler::Verdict {
      let Some(me) = current_user() else {
         return rewrite_handler::Verdict::Keep;
      };
      let json = payload.json();
      if adjust(&json, &me.to_string())
         && let Err(err) = set_raw_json(payload, &json.to_text())
      {
         write(Level::Warn, &format!("changing a reply's mentions: {err:?}"));
      }
      rewrite_handler::Verdict::Keep
   }
}
