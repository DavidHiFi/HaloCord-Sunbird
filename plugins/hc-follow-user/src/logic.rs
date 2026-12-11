//! What to do when the person you follow moves.

/// What following asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
   /// Join this channel, in this server (0 for a DM or group call).
   Join { guild: u64, channel: u64 },
   Leave,
   Stay,
}

/// The follow settings that change a step.
#[derive(Clone, Copy, Default)]
pub struct Rules {
   /// Leave voice when they leave the channel you share.
   pub leave:   bool,
   /// Only follow while you are in voice yourself.
   pub in_only: bool,
}

/// The step for the followed person moving from `old` (a channel) to `new` (server and channel),
/// while you sit in `mine`.
#[must_use]
pub fn step(old: Option<u64>, new: Option<(u64, u64)>, mine: Option<u64>, rules: Rules) -> Step {
   match new {
      Some((_, channel)) if mine == Some(channel) => Step::Stay,
      Some(_) if rules.in_only && mine.is_none() => Step::Stay,
      Some((guild, channel)) => Step::Join { guild, channel },
      None if rules.leave && mine.is_some() && mine == old => Step::Leave,
      None => Step::Stay,
   }
}

/// The user ID saved in the setting, if it holds one.
#[must_use]
pub fn followed(text: &str) -> Option<u64> {
   text.trim().parse().ok().filter(|id| *id > 0)
}

#[cfg(test)]
mod tests {
   use super::*;

   const RULES: Rules = Rules { leave: false, in_only: false };

   #[test]
   fn joins_where_they_go() {
      assert_eq!(step(None, Some((1, 10)), None, RULES), Step::Join { guild: 1, channel: 10 });
      assert_eq!(step(Some(9), Some((1, 10)), Some(9), RULES), Step::Join { guild: 1, channel: 10 });
   }

   #[test]
   fn stays_when_already_there() {
      assert_eq!(step(None, Some((1, 10)), Some(10), RULES), Step::Stay);
   }

   #[test]
   fn only_in_voice() {
      let rules = Rules { in_only: true, ..RULES };
      assert_eq!(step(None, Some((1, 10)), None, rules), Step::Stay);
      assert_eq!(step(None, Some((1, 10)), Some(4), rules), Step::Join { guild: 1, channel: 10 });
   }

   #[test]
   fn leaves_with_them_when_asked() {
      let rules = Rules { leave: true, ..RULES };
      assert_eq!(step(Some(10), None, Some(10), rules), Step::Leave);
      assert_eq!(step(Some(10), None, Some(11), rules), Step::Stay);
      assert_eq!(step(Some(10), None, Some(10), RULES), Step::Stay);
   }

   #[test]
   fn reads_the_setting() {
      assert_eq!(followed(" 123 "), Some(123));
      assert_eq!(followed(""), None);
      assert_eq!(followed("0"), None);
      assert_eq!(followed("abc"), None);
   }
}
