//! The list side of Quick Theme Switcher: shortcut text, the theme order and stepping through it.
//! Std only, so it tests on the host.

/// A key with its held modifiers, read from text like `ctrl+shift+right`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys {
   pub key:   String,
   pub ctrl:  bool,
   pub shift: bool,
   pub alt:   bool,
}

/// `text` read as a shortcut, or `None` when it is empty, has no key, two keys, or neither Ctrl
/// nor Alt (the host refuses those because they would take typed text).
#[must_use]
pub fn keys(text: &str) -> Option<Keys> {
   let mut out = Keys {
      key:   String::new(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   for part in text.split('+').map(str::trim).filter(|part| !part.is_empty()) {
      match part.to_ascii_lowercase().as_str() {
         "ctrl" | "control" | "cmd" => out.ctrl = true,
         "shift" => out.shift = true,
         "alt" | "option" => out.alt = true,
         key => {
            if !out.key.is_empty() {
               return None;
            }
            out.key = match key {
               "arrowleft" => "left",
               "arrowright" => "right",
               "arrowup" => "up",
               "arrowdown" => "down",
               other => other,
            }
            .to_owned();
         },
      }
   }
   (!out.key.is_empty() && (out.ctrl || out.alt)).then_some(out)
}

/// `keys` written back as people type it, like `Ctrl+Shift+Right`.
#[must_use]
pub fn show(keys: &Keys) -> String {
   let mut parts = Vec::new();
   if keys.ctrl {
      parts.push("Ctrl".to_owned());
   }
   if keys.shift {
      parts.push("Shift".to_owned());
   }
   if keys.alt {
      parts.push("Alt".to_owned());
   }
   let mut key = keys.key.chars();
   parts.push(match key.next() {
      Some(first) => first.to_uppercase().chain(key).collect(),
      None => String::new(),
   });
   parts.join("+")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
   /// A file in the themes folder.
   Local,
   /// A link to a CSS file.
   Online,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
   /// The file name, or the link.
   pub id:     String,
   pub name:   String,
   pub source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
   AToZ,
   ZToA,
   AsListed,
}

/// Sorts `themes` by name, ignoring case, or leaves them as listed.
pub fn sort(themes: &mut [Theme], order: Order) {
   let key = |theme: &Theme| theme.name.to_lowercase();
   match order {
      Order::AToZ => themes.sort_by_key(key),
      Order::ZToA => {
         themes.sort_by_key(key);
         themes.reverse();
      },
      Order::AsListed => {},
   }
}

/// The links in `text`, one per line or split by commas, with Vencord's `@light` and `@dark`
/// marks dropped. Only http and https links count.
#[must_use]
pub fn links(text: &str) -> Vec<String> {
   let mut out: Vec<String> = Vec::new();
   for link in text.split(['\n', ',']).map(str::trim) {
      let link = link
         .strip_prefix("@light ")
         .or_else(|| link.strip_prefix("@dark "))
         .unwrap_or(link)
         .trim();
      let web = link.starts_with("https://") || link.starts_with("http://");
      if web && !out.iter().any(|seen| seen == link) {
         out.push(link.to_owned());
      }
   }
   out
}

/// A name for a theme link: its last path part without `.css`.
#[must_use]
pub fn link_name(link: &str) -> String {
   let path = link.split(['?', '#']).next().unwrap_or(link).trim_end_matches('/');
   let last = path.rsplit('/').next().unwrap_or(path);
   let name = last.strip_suffix(".theme.css").or_else(|| last.strip_suffix(".css")).unwrap_or(last);
   if name.is_empty() { link.to_owned() } else { name.to_owned() }
}

/// The index after `at`, wrapping round, or before it when `back`.
#[must_use]
pub fn step(at: Option<usize>, len: usize, back: bool) -> Option<usize> {
   if len == 0 {
      return None;
   }
   Some(match (at, back) {
      (None, false) => 0,
      (None, true) => len - 1,
      (Some(at), false) => (at.min(len - 1) + 1) % len,
      (Some(at), true) => (at.min(len - 1) + len - 1) % len,
   })
}

/// Where the theme `id` sits in `themes`.
#[must_use]
pub fn find(themes: &[Theme], id: &str) -> Option<usize> {
   themes.iter().position(|theme| theme.id == id)
}

/// The toast after a list change, or `None` when the count stayed the same.
#[must_use]
pub fn change(before: usize, after: usize) -> Option<String> {
   let (word, count) = match after.cmp(&before) {
      std::cmp::Ordering::Equal => return None,
      std::cmp::Ordering::Greater => ("Added", after - before),
      std::cmp::Ordering::Less => ("Removed", before - after),
   };
   Some(format!("{word} {count} theme{}", if count == 1 { "" } else { "s" }))
}

#[cfg(test)]
mod tests {
   use super::*;

   fn theme(id: &str, name: &str) -> Theme {
      Theme {
         id:     id.to_owned(),
         name:   name.to_owned(),
         source: Source::Local,
      }
   }

   #[test]
   fn reads_shortcuts() {
      let next = keys(" Ctrl + Shift + ArrowRight ").unwrap();
      let parts = (next.key.as_str(), next.ctrl, next.shift, next.alt);
      assert_eq!(parts, ("right", true, true, false));
      assert_eq!(show(&next), "Ctrl+Shift+Right");
      assert_eq!(keys("alt+t").unwrap().key, "t");
      assert_eq!(keys("shift+t"), None);
      assert_eq!(keys("ctrl+shift"), None);
      assert_eq!(keys("ctrl+a+b"), None);
      assert_eq!(keys(""), None);
   }

   #[test]
   fn sorts_and_steps() {
      let mut themes = vec![theme("b.css", "beta"), theme("a.css", "Alpha"), theme("c.css", "Cat")];
      sort(&mut themes, Order::AToZ);
      assert_eq!(find(&themes, "a.css"), Some(0));
      sort(&mut themes, Order::ZToA);
      assert_eq!(themes[0].name, "Cat");
      assert_eq!(step(Some(2), 3, false), Some(0));
      assert_eq!(step(Some(0), 3, true), Some(2));
      assert_eq!(step(None, 3, false), Some(0));
      assert_eq!(step(None, 3, true), Some(2));
      assert_eq!(step(Some(9), 3, false), Some(0));
      assert_eq!(step(Some(1), 0, false), None);
   }

   #[test]
   fn reads_links() {
      let text = "@dark https://ex.ample/themes/Midnight.theme.css\nnot a link, \
                  https://ex.ample/a/b.css?v=2 , https://ex.ample/a/b.css?v=2";
      let found = links(text);
      let want = ["https://ex.ample/themes/Midnight.theme.css", "https://ex.ample/a/b.css?v=2"];
      assert_eq!(found, want);
      assert_eq!(link_name(&found[0]), "Midnight");
      assert_eq!(link_name(&found[1]), "b");
      assert_eq!(change(2, 5).as_deref(), Some("Added 3 themes"));
      assert_eq!(change(2, 1).as_deref(), Some("Removed 1 theme"));
      assert_eq!(change(2, 2), None);
   }
}
