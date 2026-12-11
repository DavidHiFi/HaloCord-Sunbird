//! Words for what solo changed.

/// The toast after soloing someone, from how many others it muted.
#[must_use]
pub fn solo_note(muted: usize) -> String {
   match muted {
      0 => "Solo on. Nobody else needed muting".to_owned(),
      1 => "Solo on. Muted 1 other person for you".to_owned(),
      count => format!("Solo on. Muted {count} other people for you"),
   }
}

/// The toast after ending solo, from how many people it unmuted.
#[must_use]
pub fn stop_note(unmuted: usize) -> String {
   match unmuted {
      0 => "Solo off".to_owned(),
      1 => "Solo off. Unmuted 1 person".to_owned(),
      count => format!("Solo off. Unmuted {count} people"),
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn counts_read_well() {
      assert_eq!(solo_note(0), "Solo on. Nobody else needed muting");
      assert_eq!(solo_note(1), "Solo on. Muted 1 other person for you");
      assert_eq!(solo_note(4), "Solo on. Muted 4 other people for you");
      assert_eq!(stop_note(0), "Solo off");
      assert_eq!(stop_note(2), "Solo off. Unmuted 2 people");
   }
}
