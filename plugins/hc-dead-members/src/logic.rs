//! What to draw beside someone who left the server. No host calls, so it tests on the host.

/// Whether the cache says a message's author is still in its server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
   /// Still a member, or there is no server (DMs, webhooks).
   Stays,
   /// Not in the server's member list.
   Left,
   /// Not read yet.
   Unknown,
}

/// The text beside the name: the cross alone, or the cross and the label.
#[must_use]
pub fn mark(standing: Standing, with_label: bool, label: &str) -> Option<String> {
   if standing != Standing::Left {
      return None;
   }
   let label = label.trim();
   Some(if with_label && !label.is_empty() { format!("✕ {label}") } else { "✕".to_owned() })
}

/// `#rgb`, `#rrggbb` or `#aarrggbb` as ARGB.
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
   fn marks() {
      assert_eq!(mark(Standing::Stays, true, "Left"), None);
      assert_eq!(mark(Standing::Unknown, true, "Left"), None);
      assert_eq!(mark(Standing::Left, false, "Left").unwrap(), "✕");
      assert_eq!(mark(Standing::Left, true, " Left server ").unwrap(), "✕ Left server");
      assert_eq!(mark(Standing::Left, true, "  ").unwrap(), "✕");
   }

   #[test]
   fn colors() {
      assert_eq!(color("#ED4245"), Some(0xFFED_4245));
      assert_eq!(color("nope"), None);
   }
}
