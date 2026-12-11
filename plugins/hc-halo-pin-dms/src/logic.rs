//! The pinned DMs list, how it is saved, and the `/pinned` answer, with no
//! Sunbird calls, so it tests on the host.

/// The storage key for `account`'s pins.
#[must_use]
pub fn key(account: u64) -> String {
   format!("pins:{account}")
}

/// Pinned DM channel ids from saved JSON, an array of id strings or numbers, in pin order,
/// without repeats. Anything else reads as no pins.
#[must_use]
pub fn parse_pins(json: &str) -> Vec<u64> {
   let inner = json.trim().strip_prefix('[').and_then(|rest| rest.strip_suffix(']')).unwrap_or("");
   let mut pins = Vec::new();
   for item in inner.split(',') {
      let item = item.trim().trim_matches('"');
      if let Ok(id) = item.parse::<u64>()
         && id > 0
         && !pins.contains(&id)
      {
         pins.push(id);
      }
   }
   pins
}

/// `pins` as saved JSON: an array of id strings, as Discord writes ids.
#[must_use]
pub fn pins_json(pins: &[u64]) -> String {
   let items: Vec<String> = pins.iter().map(|id| format!("\"{id}\"")).collect();
   format!("[{}]", items.join(","))
}

/// Adds `channel` at the end of `pins`. False when it was pinned already.
pub fn pin(pins: &mut Vec<u64>, channel: u64) -> bool {
   if pins.contains(&channel) {
      return false;
   }
   pins.push(channel);
   true
}

/// Takes `channel` out of `pins`. False when it was not pinned.
pub fn unpin(pins: &mut Vec<u64>, channel: u64) -> bool {
   let before = pins.len();
   pins.retain(|pinned| *pinned != channel);
   pins.len() != before
}

/// What `/pinned` knows of one pinned DM.
pub struct Entry {
   pub channel: u64,
   /// The other person in a one-to-one DM.
   pub user:    Option<u64>,
   /// A group DM's name, when it has one.
   pub name:    Option<String>,
}

/// The `/pinned` answer: a line per pinned DM with the link that opens it.
#[must_use]
pub fn reply(entries: &[Entry]) -> String {
   if entries.is_empty() {
      return "No pinned DMs yet. Right-click someone you have a DM with and pick Pin DM.".to_owned();
   }
   let mut lines = vec![format!("📌 Pinned DMs ({})", entries.len())];
   for entry in entries {
      let who = match (entry.user, entry.name.as_deref()) {
         (Some(user), _) => format!("<@{user}>"),
         (None, Some(name)) if !name.trim().is_empty() => name.trim().to_owned(),
         (None, _) => "Group DM".to_owned(),
      };
      lines.push(format!("{who}: https://discord.com/channels/@me/{}", entry.channel));
   }
   lines.join("\n")
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn saved_pins_round_trip() {
      let pins = vec![30, 10, 20];
      assert_eq!(pins_json(&pins), r#"["30","10","20"]"#);
      assert_eq!(parse_pins(&pins_json(&pins)), pins);
      assert_eq!(parse_pins(r#"[ "5", 6, "5", "x", 0 ]"#), vec![5, 6]);
      assert!(parse_pins("null").is_empty());
      assert!(parse_pins("[]").is_empty());
      assert_eq!(key(7), "pins:7");
   }

   #[test]
   fn pin_and_unpin_keep_order() {
      let mut pins = vec![1, 2];
      assert!(pin(&mut pins, 3));
      assert!(!pin(&mut pins, 2));
      assert_eq!(pins, vec![1, 2, 3]);
      assert!(unpin(&mut pins, 2));
      assert!(!unpin(&mut pins, 9));
      assert_eq!(pins, vec![1, 3]);
   }

   #[test]
   fn reply_lists_links() {
      let entries = [
         Entry { channel: 11, user: Some(5), name: None },
         Entry { channel: 12, user: None, name: Some("Squad".to_owned()) },
         Entry { channel: 13, user: None, name: None },
      ];
      assert_eq!(
         reply(&entries),
         "📌 Pinned DMs (3)\n<@5>: https://discord.com/channels/@me/11\nSquad: https://discord.com/channels/@me/12\nGroup DM: https://discord.com/channels/@me/13"
      );
      assert!(reply(&[]).starts_with("No pinned DMs"));
   }
}
