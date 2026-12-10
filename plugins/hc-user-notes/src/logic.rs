//! Notes kept per person, stored as one JSON object of id to text.

use std::collections::BTreeMap;

pub fn quote(text: &str) -> String {
   let mut out = String::with_capacity(text.len() + 2);
   out.push('"');
   for c in text.chars() {
      match c {
         '"' => out.push_str("\\\""),
         '\\' => out.push_str("\\\\"),
         '\n' => out.push_str("\\n"),
         '\r' => out.push_str("\\r"),
         '\t' => out.push_str("\\t"),
         c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
         c => out.push(c),
      }
   }
   out.push('"');
   out
}

/// `{"id":"note",...}`, ids in order so saves are stable.
pub fn encode(notes: &BTreeMap<u64, String>) -> String {
   let rows: Vec<String> = notes
      .iter()
      .map(|(id, note)| format!("{}:{}", quote(&id.to_string()), quote(note)))
      .collect();
   format!("{{{}}}", rows.join(","))
}

/// Adds Discord's own notes to `notes`. A person who already has a note here keeps it unless
/// `overwrite`. Gives how many were added or changed.
pub fn merge(
   notes: &mut BTreeMap<u64, String>,
   found: Vec<(u64, String)>,
   overwrite: bool,
) -> usize {
   let mut changed = 0;
   for (id, note) in found {
      let note = note.trim().to_owned();
      if note.is_empty() {
         continue;
      }
      let keep = notes.get(&id).is_some_and(|old| !old.is_empty() && (!overwrite || *old == note));
      if !keep {
         notes.insert(id, note);
         changed += 1;
      }
   }
   changed
}

/// Notes whose text holds `search`, ignoring case, or whose id is `search`.
pub fn find<'a>(notes: &'a BTreeMap<u64, String>, search: &str) -> Vec<(u64, &'a str)> {
   let search = search.trim().to_lowercase();
   notes
      .iter()
      .filter(|(id, note)| {
         search.is_empty() || note.to_lowercase().contains(&search) || id.to_string() == search
      })
      .map(|(id, note)| (*id, note.as_str()))
      .collect()
}

/// One line per note, cut to `limit` characters with a count of what was left out.
pub fn listing(found: &[(u64, &str)], limit: usize) -> String {
   let mut out = String::new();
   for (shown, (id, note)) in found.iter().enumerate() {
      let flat: String = note.split_whitespace().collect::<Vec<_>>().join(" ");
      let flat: String = if flat.chars().count() > 120 {
         flat.chars().take(119).chain(['…']).collect()
      } else {
         flat
      };
      let line = format!("- <@{id}>: {flat}\n");
      let rest = found.len() - shown;
      let tail = format!("…and {rest} more");
      if out.chars().count() + line.chars().count() + tail.chars().count() > limit {
         out.push_str(&tail);
         return out;
      }
      out.push_str(&line);
   }
   out.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn encodes_in_order() {
      let mut notes = BTreeMap::new();
      notes.insert(20, "two \"quoted\"\nlines".to_owned());
      notes.insert(10, "one".to_owned());
      assert_eq!(encode(&notes), r#"{"10":"one","20":"two \"quoted\"\nlines"}"#);
   }

   #[test]
   fn merge_keeps_own_notes() {
      let mut notes = BTreeMap::new();
      notes.insert(1, "mine".to_owned());
      let found = vec![(1, "theirs".to_owned()), (2, " new ".to_owned()), (3, "  ".to_owned())];
      assert_eq!(merge(&mut notes, found.clone(), false), 1);
      assert_eq!(notes[&1], "mine");
      assert_eq!(notes[&2], "new");
      assert!(!notes.contains_key(&3));
      assert_eq!(merge(&mut notes, found, true), 1);
      assert_eq!(notes[&1], "theirs");
   }

   #[test]
   fn finds_by_text_or_id() {
      let mut notes = BTreeMap::new();
      notes.insert(5, "Plays Bass".to_owned());
      notes.insert(6, "drums".to_owned());
      assert_eq!(find(&notes, "bass").len(), 1);
      assert_eq!(find(&notes, "6")[0].0, 6);
      assert_eq!(find(&notes, "").len(), 2);
   }

   #[test]
   fn listing_cuts() {
      let found = vec![(1, "a"), (2, "b"), (3, "c")];
      assert_eq!(listing(&found, 1000), "- <@1>: a\n- <@2>: b\n- <@3>: c");
      assert_eq!(listing(&found, 30), "- <@1>: a\n…and 2 more");
   }
}
