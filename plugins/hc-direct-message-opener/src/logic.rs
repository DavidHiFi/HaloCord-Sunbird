//! Reading a user ID out of what was typed.

/// The user ID in `text`: a bare ID or a mention like `<@123>` or `<@!123>`.
#[must_use]
pub fn user_id(text: &str) -> Option<u64> {
   let text = text.trim();
   let inner = text.strip_prefix("<@").and_then(|rest| rest.strip_suffix('>')).map_or(text, |rest| rest.trim_start_matches('!'));
   if !(15..=20).contains(&inner.len()) || !inner.bytes().all(|byte| byte.is_ascii_digit()) {
      return None;
   }
   inner.parse().ok().filter(|id| *id > 0)
}

/// The JSON body that asks Discord for the DM with `user`.
#[must_use]
pub fn open_body(user: u64) -> String {
   format!("{{\"recipient_id\":\"{user}\"}}")
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn reads_ids() {
      assert_eq!(user_id("123456789012345678"), Some(123_456_789_012_345_678));
      assert_eq!(user_id("  123456789012345678 "), Some(123_456_789_012_345_678));
      assert_eq!(user_id("<@123456789012345678>"), Some(123_456_789_012_345_678));
      assert_eq!(user_id("<@!123456789012345678>"), Some(123_456_789_012_345_678));
   }

   #[test]
   fn refuses_junk() {
      assert_eq!(user_id(""), None);
      assert_eq!(user_id("hello"), None);
      assert_eq!(user_id("1234"), None);
      assert_eq!(user_id("12345678901234567a"), None);
      assert_eq!(user_id("000000000000000000"), None);
      assert_eq!(user_id("123456789012345678901"), None);
   }

   #[test]
   fn body() {
      assert_eq!(open_body(42), r#"{"recipient_id":"42"}"#);
   }
}
