//! Timing text and colours for the fetch timer. No host calls, so it tests on the host.

/// How a fetch time is written: `850ms` or `0.85s`, and nothing over a minute (a stuck request).
#[must_use]
pub fn took(ms: u64, in_ms: bool) -> Option<String> {
   if ms > 60_000 {
      return None;
   }
   Some(if in_ms {
      format!("{ms}ms")
   } else {
      format!("{}.{:02}s", ms / 1000, ms % 1000 / 10)
   })
}

/// Whether a messages request is a first page (a channel being opened), not scrolling back.
#[must_use]
pub fn first_page(query: &[(String, String)]) -> bool {
   !query.iter().any(|(key, _)| matches!(key.as_str(), "before" | "after" | "around"))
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
   fn times() {
      assert_eq!(took(850, true).unwrap(), "850ms");
      assert_eq!(took(850, false).unwrap(), "0.85s");
      assert_eq!(took(12_345, false).unwrap(), "12.34s");
      assert_eq!(took(60_001, true), None);
   }

   #[test]
   fn pages() {
      assert!(first_page(&[("limit".into(), "50".into())]));
      assert!(!first_page(&[("before".into(), "1".into()), ("limit".into(), "50".into())]));
   }

   #[test]
   fn colors() {
      assert_eq!(color("#00d166"), Some(0xFF00_D166));
   }
}
