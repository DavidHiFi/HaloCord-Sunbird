/// The longest plugin name the host accepts, in bytes.
pub const NAME_LIMIT: usize = 64;

/// The plugin the button should open: `None` for the list of every plugin, or the trimmed name
/// when it is short enough and has no control characters.
#[must_use]
pub fn target(name: &str) -> Option<&str> {
   let name = name.trim();
   (!name.is_empty() && name.len() <= NAME_LIMIT && !name.chars().any(char::is_control))
      .then_some(name)
}

/// The panel's title: the user's text, or `fallback` when that is blank.
#[must_use]
pub fn title<'a>(text: &'a str, fallback: &'a str) -> &'a str {
   let text = text.trim();
   if text.is_empty() { fallback } else { text }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn blank_names_open_the_list() {
      assert_eq!(target(""), None);
      assert_eq!(target("   "), None);
   }

   #[test]
   fn names_are_trimmed() {
      assert_eq!(target("  hc-top-bar "), Some("hc-top-bar"));
   }

   #[test]
   fn long_or_broken_names_open_the_list() {
      assert_eq!(target(&"a".repeat(NAME_LIMIT + 1)), None);
      assert_eq!(target(&"a".repeat(NAME_LIMIT)).map(str::len), Some(NAME_LIMIT));
      assert_eq!(target("hc-top\nbar"), None);
   }

   #[test]
   fn blank_titles_fall_back() {
      assert_eq!(title("  ", "Plugins"), "Plugins");
      assert_eq!(title(" Mods ", "Plugins"), "Mods");
   }
}
