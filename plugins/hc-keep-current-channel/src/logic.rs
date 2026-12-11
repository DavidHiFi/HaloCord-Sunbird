//! The saved place, one per account.

/// The storage key for `user`'s place.
#[must_use]
pub fn key(user: u64) -> String {
   format!("place-{user}")
}

/// The stored form: a JSON string with the server (0 for DMs) and the channel, so snowflakes keep
/// every digit.
#[must_use]
pub fn encode(guild: Option<u64>, channel: u64) -> String {
   format!("\"{} {channel}\"", guild.unwrap_or(0))
}

/// Reads what `encode` wrote.
#[must_use]
pub fn decode(json: &str) -> Option<(Option<u64>, u64)> {
   let text = json.trim().strip_prefix('"')?.strip_suffix('"')?;
   let (guild, channel) = text.split_once(' ')?;
   let guild: u64 = guild.parse().ok()?;
   let channel: u64 = channel.parse().ok().filter(|channel| *channel > 0)?;
   Some(((guild != 0).then_some(guild), channel))
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn round_trips() {
      assert_eq!(decode(&encode(Some(1_234_567_890_123_456_789), 42)), Some((Some(1_234_567_890_123_456_789), 42)));
      assert_eq!(decode(&encode(None, 42)), Some((None, 42)));
   }

   #[test]
   fn rejects_junk() {
      assert_eq!(decode("\"1 0\""), None);
      assert_eq!(decode("12"), None);
      assert_eq!(decode("\"a b\""), None);
   }

   #[test]
   fn keys_per_account() {
      assert_eq!(key(7), "place-7");
   }
}
