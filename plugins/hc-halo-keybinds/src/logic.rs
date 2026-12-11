//! Reading the key settings for Halo Keybinds and remembering the last call. Kept to std so it
//! runs under plain `rustc --test`.

/// A key with the keys held with it, as the user typed it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Keys {
   pub key:   String,
   pub ctrl:  bool,
   pub shift: bool,
   pub alt:   bool,
}

/// Why a key setting can't be used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
   /// Two main keys, like `ctrl+j+k`.
   TwoKeys,
   /// A plain key without Ctrl or Alt would fire while typing in every program.
   NeedsCtrlOrAlt,
}

impl Refusal {
   #[must_use]
   pub const fn text(self) -> &'static str {
      match self {
         Self::TwoKeys => "has more than one key",
         Self::NeedsCtrlOrAlt => "needs Ctrl or Alt (F13 to F24 work alone)",
      }
   }
}

/// F13 to F24, which no keyboard types with, so they may be used alone.
#[must_use]
pub fn spare_function_key(key: &str) -> bool {
   key.strip_prefix(['f', 'F'])
      .and_then(|n| n.parse::<u8>().ok())
      .is_some_and(|n| (13..=24).contains(&n))
}

/// Reads a setting like `ctrl+alt+m`. Empty means the key is off.
pub fn parse(text: &str) -> Result<Option<Keys>, Refusal> {
   let mut keys = Keys { key: String::new(), ctrl: false, shift: false, alt: false };
   for part in text.split('+').map(str::trim).filter(|part| !part.is_empty()) {
      match part.to_ascii_lowercase().as_str() {
         "ctrl" | "control" => keys.ctrl = true,
         "shift" => keys.shift = true,
         "alt" => keys.alt = true,
         _ if keys.key.is_empty() => keys.key = part.to_ascii_lowercase(),
         _ => return Err(Refusal::TwoKeys),
      }
   }
   if keys.key.is_empty() {
      return Ok(None);
   }
   if !(keys.ctrl || keys.alt || spare_function_key(&keys.key)) {
      return Err(Refusal::NeedsCtrlOrAlt);
   }
   Ok(Some(keys))
}

/// The keys as people write them, like `Ctrl+Alt+M`.
#[must_use]
pub fn label(keys: &Keys) -> String {
   let mut out = String::new();
   for (held, name) in [(keys.ctrl, "Ctrl+"), (keys.shift, "Shift+"), (keys.alt, "Alt+")] {
      if held {
         out.push_str(name);
      }
   }
   let mut chars = keys.key.chars();
   if let Some(first) = chars.next() {
      out.extend(first.to_uppercase());
      out.push_str(chars.as_str());
   }
   out
}

/// The last call, saved as `guild:channel` with an empty guild for a DM or group call.
#[must_use]
pub fn save_call(guild: Option<u64>, channel: u64) -> String {
   format!("{}:{channel}", guild.map(|guild| guild.to_string()).unwrap_or_default())
}

/// Reads what `save_call` wrote.
#[must_use]
pub fn load_call(text: &str) -> Option<(Option<u64>, u64)> {
   let (guild, channel) = text.trim().split_once(':')?;
   let guild = if guild.is_empty() { None } else { Some(guild.parse().ok()?) };
   Some((guild, channel.parse().ok()?))
}

#[cfg(test)]
mod tests {
   use super::*;

   fn keys(key: &str, ctrl: bool, shift: bool, alt: bool) -> Keys {
      Keys { key: key.to_owned(), ctrl, shift, alt }
   }

   #[test]
   fn reads_keys() {
      assert_eq!(parse("ctrl+alt+m"), Ok(Some(keys("m", true, false, true))));
      assert_eq!(parse(" Ctrl + Shift + F5 "), Ok(Some(keys("f5", true, true, false))));
      assert_eq!(parse("alt+space"), Ok(Some(keys("space", false, false, true))));
   }

   #[test]
   fn empty_is_off() {
      assert_eq!(parse(""), Ok(None));
      assert_eq!(parse("  "), Ok(None));
      assert_eq!(parse("ctrl+"), Ok(None));
   }

   #[test]
   fn plain_keys_need_ctrl_or_alt() {
      assert_eq!(parse("m"), Err(Refusal::NeedsCtrlOrAlt));
      assert_eq!(parse("shift+m"), Err(Refusal::NeedsCtrlOrAlt));
      assert_eq!(parse("f12"), Err(Refusal::NeedsCtrlOrAlt));
      assert_eq!(parse("F13"), Ok(Some(keys("f13", false, false, false))));
      assert_eq!(parse("f24"), Ok(Some(keys("f24", false, false, false))));
      assert_eq!(parse("f25"), Err(Refusal::NeedsCtrlOrAlt));
   }

   #[test]
   fn one_main_key_only() {
      assert_eq!(parse("ctrl+j+k"), Err(Refusal::TwoKeys));
   }

   #[test]
   fn labels() {
      assert_eq!(label(&keys("m", true, false, true)), "Ctrl+Alt+M");
      assert_eq!(label(&keys("f13", false, false, false)), "F13");
      assert_eq!(label(&keys("space", false, true, true)), "Shift+Alt+Space");
   }

   #[test]
   fn calls_round_trip() {
      assert_eq!(load_call(&save_call(Some(1), 2)), Some((Some(1), 2)));
      assert_eq!(load_call(&save_call(None, 3)), Some((None, 3)));
      assert_eq!(load_call("x:1"), None);
      assert_eq!(load_call("12"), None);
      assert_eq!(load_call(""), None);
   }
}
