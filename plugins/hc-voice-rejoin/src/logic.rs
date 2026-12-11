//! Remembering the voice channel to come back to.

/// The last voice channel seen, and when.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Last {
   /// 0 for a DM or group call.
   pub guild:   u64,
   pub channel: u64,
   /// Milliseconds since the Unix epoch.
   pub at:      u64,
}

/// When to rejoin.
#[derive(Clone, Copy, Default)]
pub struct Rules {
   /// How long after the last sighting a rejoin still happens, in milliseconds. 0 means always.
   pub within_ms: u64,
   /// Rejoin DM and group calls only.
   pub dms_only:  bool,
}

/// The stored form: a JSON string holding three numbers, so snowflakes keep every digit.
#[must_use]
pub fn encode(last: Last) -> String {
   format!("\"{} {} {}\"", last.guild, last.channel, last.at)
}

/// Reads what `encode` wrote.
#[must_use]
pub fn decode(json: &str) -> Option<Last> {
   let text = json.trim().strip_prefix('"')?.strip_suffix('"')?;
   let mut parts = text.split(' ').map(str::parse::<u64>);
   let last = Last { guild: parts.next()?.ok()?, channel: parts.next()?.ok()?, at: parts.next()?.ok()? };
   (parts.next().is_none() && last.channel > 0).then_some(last)
}

/// Whether to rejoin `last` at `now`.
#[must_use]
pub fn should_rejoin(last: Last, now: u64, rules: Rules) -> bool {
   (!rules.dms_only || last.guild == 0) && (rules.within_ms == 0 || now.saturating_sub(last.at) <= rules.within_ms)
}

#[cfg(test)]
mod tests {
   use super::*;

   const LAST: Last = Last { guild: 1_234_567_890_123_456_789, channel: 987_654_321_098_765_432, at: 1_000_000 };

   #[test]
   fn round_trips() {
      assert_eq!(decode(&encode(LAST)), Some(LAST));
      assert_eq!(decode("\"0 5 7\""), Some(Last { guild: 0, channel: 5, at: 7 }));
   }

   #[test]
   fn rejects_junk() {
      assert_eq!(decode("5"), None);
      assert_eq!(decode("\"1 2\""), None);
      assert_eq!(decode("\"1 0 3\""), None);
      assert_eq!(decode("\"1 2 3 4\""), None);
   }

   #[test]
   fn honours_the_window() {
      let rules = Rules { within_ms: 60_000, dms_only: false };
      assert!(should_rejoin(LAST, 1_050_000, rules));
      assert!(!should_rejoin(LAST, 1_070_000, rules));
      assert!(should_rejoin(LAST, 9_000_000, Rules::default()));
   }

   #[test]
   fn dms_only() {
      let rules = Rules { within_ms: 0, dms_only: true };
      assert!(!should_rejoin(LAST, 1_000_000, rules));
      assert!(should_rejoin(Last { guild: 0, ..LAST }, 1_000_000, rules));
   }
}
