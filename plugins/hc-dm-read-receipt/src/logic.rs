//! Who has seen your last DM: Discord ids grow with time, so a reply newer than
//! your last message means the other person had the chat open after it.

use std::collections::HashMap;

/// What to draw under your last message in a DM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
   /// They wrote after your last message.
   Seen,
   /// They are typing in the chat right now.
   Typing,
}

#[derive(Clone, Copy, Debug, Default)]
struct Chat {
   mine:   u64,
   theirs: u64,
   /// When their typing runs out, in milliseconds since 1970; 0 when they are
   /// not typing.
   typing: u64,
}

/// Your last message and theirs in each DM seen so far.
#[derive(Debug, Default)]
pub struct Receipts {
   chats: HashMap<u64, Chat>,
}

impl Receipts {
   /// Records message `id` in DM `channel`. Gives back your messages whose mark
   /// may have changed.
   pub fn message(&mut self, channel: u64, id: u64, own: bool) -> Vec<u64> {
      let chat = self.chats.entry(channel).or_default();
      if own {
         if id <= chat.mine {
            return Vec::new();
         }
         let old = chat.mine;
         chat.mine = id;
         [old, id].into_iter().filter(|id| *id != 0).collect()
      } else {
         if id <= chat.theirs {
            return Vec::new();
         }
         chat.theirs = id;
         chat.typing = 0;
         Some(chat.mine).filter(|id| *id != 0).into_iter().collect()
      }
   }

   /// Marks the other person typing in `channel` until `until`. Gives back your
   /// last message.
   pub fn typing(&mut self, channel: u64, until: u64) -> Option<u64> {
      let chat = self.chats.entry(channel).or_default();
      chat.typing = until;
      Some(chat.mine).filter(|id| *id != 0)
   }

   /// Ends typing in `channel` once it ran out by `now`. Gives back your last
   /// message when it did.
   pub fn typing_over(&mut self, channel: u64, now: u64) -> Option<u64> {
      let chat = self.chats.get_mut(&channel)?;
      if chat.typing == 0 || chat.typing > now {
         return None;
      }
      chat.typing = 0;
      Some(chat.mine).filter(|id| *id != 0)
   }

   /// Forgets message `id` when it was your last one in `channel`. Gives back
   /// whether it was.
   pub fn deleted(&mut self, channel: u64, id: u64) -> bool {
      match self.chats.get_mut(&channel) {
         Some(chat) if chat.mine == id => {
            chat.mine = 0;
            true
         },
         _ => false,
      }
   }

   /// The mark for your message `id` at time `now`, when it is your last one in
   /// a DM.
   #[must_use]
   pub fn mark(&self, id: u64, now: u64, show_typing: bool) -> Option<Mark> {
      let chat = self
         .chats
         .values()
         .find(|chat| chat.mine == id && id != 0)?;
      if show_typing && chat.typing > now {
         Some(Mark::Typing)
      } else if chat.theirs > chat.mine {
         Some(Mark::Seen)
      } else {
         None
      }
   }
}

/// The text under the message: typing means they have the chat open, so it
/// counts as seen.
#[must_use]
pub fn label(mark: Mark, seen: &str, typing: &str) -> String {
   let seen = seen.trim();
   let typing = typing.trim();
   match mark {
      Mark::Seen => seen.to_owned(),
      Mark::Typing if seen.is_empty() => typing.to_owned(),
      Mark::Typing if typing.is_empty() => seen.to_owned(),
      Mark::Typing => format!("{seen} \u{b7} {typing}"),
   }
}

/// Whether a channel type is a DM worth marking: 1 is a one-to-one DM, 3 a
/// group DM.
#[must_use]
pub const fn is_dm(kind: i64, groups: bool) -> bool {
   kind == 1 || (groups && kind == 3)
}

/// A hex color like `#B5BAC1`, `fff` or `80FFFFFF` as ARGB.
#[must_use]
pub fn color(text: &str) -> Option<u32> {
   let hex = text.trim().trim_start_matches('#');
   let value = u32::from_str_radix(hex, 16).ok()?;
   match hex.len() {
      3 => {
         let (r, g, b) = ((value >> 8) & 0xF, (value >> 4) & 0xF, value & 0xF);
         Some(0xFF00_0000 | ((r * 0x11) << 16) | ((g * 0x11) << 8) | (b * 0x11))
      },
      6 => Some(0xFF00_0000 | value),
      8 => Some(value),
      _ => None,
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn a_newer_reply_marks_your_last_message_seen() {
      let mut receipts = Receipts::default();
      assert_eq!(receipts.message(1, 10, true), vec![10]);
      assert_eq!(receipts.mark(10, 0, true), None);
      assert_eq!(receipts.message(1, 11, false), vec![10]);
      assert_eq!(receipts.mark(10, 0, true), Some(Mark::Seen));
   }

   #[test]
   fn only_your_last_message_carries_the_mark() {
      let mut receipts = Receipts::default();
      receipts.message(1, 10, true);
      receipts.message(1, 11, false);
      assert_eq!(receipts.message(1, 12, true), vec![10, 12]);
      assert_eq!(receipts.mark(10, 0, true), None);
      assert_eq!(receipts.mark(12, 0, true), None);
   }

   #[test]
   fn older_messages_loaded_later_change_nothing() {
      let mut receipts = Receipts::default();
      receipts.message(1, 20, true);
      receipts.message(1, 21, false);
      assert!(receipts.message(1, 5, true).is_empty());
      assert!(receipts.message(1, 6, false).is_empty());
      assert_eq!(receipts.mark(20, 0, true), Some(Mark::Seen));
   }

   #[test]
   fn typing_shows_then_runs_out() {
      let mut receipts = Receipts::default();
      receipts.message(1, 10, true);
      assert_eq!(receipts.typing(1, 1_000), Some(10));
      assert_eq!(receipts.mark(10, 500, true), Some(Mark::Typing));
      assert_eq!(receipts.mark(10, 500, false), None);
      assert_eq!(receipts.typing_over(1, 500), None);
      assert_eq!(receipts.typing_over(1, 1_000), Some(10));
      assert_eq!(receipts.mark(10, 1_500, true), None);
   }

   #[test]
   fn a_reply_ends_typing() {
      let mut receipts = Receipts::default();
      receipts.message(1, 10, true);
      receipts.typing(1, 1_000);
      receipts.message(1, 11, false);
      assert_eq!(receipts.mark(10, 500, true), Some(Mark::Seen));
      assert_eq!(receipts.typing_over(1, 2_000), None);
   }

   #[test]
   fn deleting_your_last_message_clears_it() {
      let mut receipts = Receipts::default();
      receipts.message(1, 10, true);
      receipts.message(1, 11, false);
      assert!(!receipts.deleted(1, 9));
      assert!(receipts.deleted(1, 10));
      assert_eq!(receipts.mark(10, 0, true), None);
   }

   #[test]
   fn chats_stay_apart() {
      let mut receipts = Receipts::default();
      receipts.message(1, 10, true);
      receipts.message(2, 30, false);
      assert_eq!(receipts.mark(10, 0, true), None);
   }

   #[test]
   fn labels() {
      assert_eq!(label(Mark::Seen, "Seen", "typing..."), "Seen");
      assert_eq!(
         label(Mark::Typing, "Seen", "typing..."),
         "Seen \u{b7} typing..."
      );
      assert_eq!(label(Mark::Typing, "", "typing..."), "typing...");
      assert_eq!(label(Mark::Typing, "Seen", " "), "Seen");
   }

   #[test]
   fn dm_kinds() {
      assert!(is_dm(1, false));
      assert!(!is_dm(3, false));
      assert!(is_dm(3, true));
      assert!(!is_dm(0, true));
   }

   #[test]
   fn colors() {
      assert_eq!(color("#B5BAC1"), Some(0xFFB5_BAC1));
      assert_eq!(color("fff"), Some(0xFFFF_FFFF));
      assert_eq!(color("grey"), None);
   }
}
