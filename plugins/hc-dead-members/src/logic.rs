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
         Some(0xFF00_0000 | (r * 0x11) << 16 | (g * 0x11) << 8 | b * 0x11)
      },
      6 => Some(0xFF00_0000 | value),
      8 => Some(value),
      _ => None,
   }
}

/// Inserts into a cache that empties itself once it holds `max` entries, so a long session stays flat.
/// Dropped entries are read again from Discord's cache when they are next shown.
pub fn insert_capped<K: std::hash::Hash + Eq, V>(map: &mut std::collections::HashMap<K, V>, key: K, value: V, max: usize) {
   if map.len() >= max && !map.contains_key(&key) {
      map.clear();
   }
   map.insert(key, value);
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn capped_cache_stays_under_its_limit() {
      let mut map = std::collections::HashMap::new();
      for n in 0..10_000u64 {
         insert_capped(&mut map, (n, n), true, 100);
         assert!(map.len() <= 100);
      }
      // Updating a key already held never empties the cache.
      let before = map.len();
      let held = *map.keys().next().unwrap();
      insert_capped(&mut map, held, false, before);
      assert_eq!(map.len(), before);
      assert_eq!(map.get(&held), Some(&false));
   }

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
