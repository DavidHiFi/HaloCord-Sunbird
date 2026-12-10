//! Which new messages get a banner and what it says, with no Sunbird calls,
//! so it tests on the host.

use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
   Dm,
   Group,
   Server,
}

impl Place {
   /// From a message's `channel_type`, or the guild id when that is missing.
   #[must_use]
   pub fn of(channel_type: Option<u64>, guild: Option<u64>) -> Self {
      match (channel_type, guild) {
         (Some(1), _) => Self::Dm,
         (Some(3), _) => Self::Group,
         (_, Some(_)) => Self::Server,
         (None, None) => Self::Dm,
         (Some(_), None) => Self::Group,
      }
   }
}

pub struct Rules {
   pub dms:            bool,
   pub groups:         bool,
   pub friends:        bool,
   pub ignore_bots:    bool,
   pub ignored_users:  HashSet<u64>,
   pub always_channel: HashSet<u64>,
}

pub struct Seen {
   pub me:      u64,
   pub author:  u64,
   pub channel: u64,
   pub place:   Place,
   pub bot:     bool,
   pub friend:  bool,
}

/// Whether the message gets a banner.
#[must_use]
pub fn wanted(seen: &Seen, rules: &Rules) -> bool {
   if seen.author == seen.me || rules.ignored_users.contains(&seen.author) {
      return false;
   }
   if rules.always_channel.contains(&seen.channel) {
      return true;
   }
   if seen.bot && rules.ignore_bots {
      return false;
   }
   match seen.place {
      Place::Dm => rules.dms,
      Place::Group => rules.groups,
      Place::Server => rules.friends && seen.friend,
   }
}

/// Ids in a comma or space separated list.
#[must_use]
pub fn ids(list: &str) -> HashSet<u64> {
   list.split([',', ' ', ';', '\n'])
      .filter_map(|item| item.trim().parse().ok())
      .collect()
}

/// The banner text: the message cut to `limit` characters, or a word about
/// its files when it has no text.
#[must_use]
pub fn preview(content: &str, files: usize, limit: usize) -> String {
   let text = content.trim();
   if text.is_empty() {
      return match files {
         0 => "Sent a message".to_owned(),
         1 => "Sent a file".to_owned(),
         n => format!("Sent {n} files"),
      };
   }
   let mut chars = text.chars();
   let cut: String = chars.by_ref().take(limit.max(1)).collect();
   if chars.next().is_some() { format!("{}…", cut.trim_end()) } else { cut }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn rules() -> Rules {
      Rules {
         dms:            true,
         groups:         false,
         friends:        true,
         ignore_bots:    true,
         ignored_users:  ids("5, 6"),
         always_channel: ids("77"),
      }
   }

   fn seen(author: u64, place: Place) -> Seen {
      Seen {
         me: 1,
         author,
         channel: 10,
         place,
         bot: false,
         friend: false,
      }
   }

   #[test]
   fn places() {
      assert_eq!(Place::of(Some(1), None), Place::Dm);
      assert_eq!(Place::of(Some(3), None), Place::Group);
      assert_eq!(Place::of(Some(0), Some(9)), Place::Server);
      assert_eq!(Place::of(None, Some(9)), Place::Server);
   }

   #[test]
   fn filters() {
      let rules = rules();
      assert!(wanted(&seen(2, Place::Dm), &rules));
      assert!(!wanted(&seen(1, Place::Dm), &rules));
      assert!(!wanted(&seen(5, Place::Dm), &rules));
      assert!(!wanted(&seen(2, Place::Group), &rules));
      assert!(!wanted(&seen(2, Place::Server), &rules));
      let mut friend = seen(2, Place::Server);
      friend.friend = true;
      assert!(wanted(&friend, &rules));
      let mut bot = seen(2, Place::Dm);
      bot.bot = true;
      assert!(!wanted(&bot, &rules));
      let mut always = seen(2, Place::Server);
      always.channel = 77;
      assert!(wanted(&always, &rules));
   }

   #[test]
   fn previews() {
      assert_eq!(preview("hello", 0, 10), "hello");
      assert_eq!(preview("hello world", 0, 5), "hello…");
      assert_eq!(preview("  ", 2, 5), "Sent 2 files");
      assert_eq!(preview("", 0, 5), "Sent a message");
   }
}
