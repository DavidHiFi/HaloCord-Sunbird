//! Whether a reply to you should ping you, from the settings.

/// The three settings, with the ID lists already split.
pub struct Rules {
   pub always:    bool,
   pub whitelist: Vec<String>,
   pub blacklist: Vec<String>,
}

/// IDs from a comma, space or newline separated list, keeping only digits.
pub fn ids(raw: &str) -> Vec<String> {
   raw.split(|c: char| c == ',' || c.is_whitespace())
      .map(str::trim)
      .filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))
      .map(str::to_owned)
      .collect()
}

/// Whether you should be in the mentions of a message by `author` replying to `replied_author`,
/// or none when the message is not someone else's reply to you.
pub fn wanted(me: &str, author: &str, replied_author: &str, rules: &Rules) -> Option<bool> {
   if author == me || replied_author != me {
      return None;
   }
   if rules.blacklist.iter().any(|id| id == author) {
      return Some(false);
   }
   Some(rules.always || rules.whitelist.iter().any(|id| id == author))
}

#[cfg(test)]
mod tests {
   use super::*;

   fn rules(always: bool) -> Rules {
      Rules {
         always,
         whitelist: ids("111, 222"),
         blacklist: ids("333\n444 x"),
      }
   }

   #[test]
   fn parses_lists() {
      assert_eq!(ids(" 1,2 ,, 3\nabc "), vec!["1", "2", "3"]);
   }

   #[test]
   fn only_replies_to_me_from_others() {
      assert_eq!(wanted("9", "9", "9", &rules(true)), None);
      assert_eq!(wanted("9", "111", "8", &rules(true)), None);
   }

   #[test]
   fn lists_and_always() {
      assert_eq!(wanted("9", "111", "9", &rules(false)), Some(true));
      assert_eq!(wanted("9", "555", "9", &rules(false)), Some(false));
      assert_eq!(wanted("9", "555", "9", &rules(true)), Some(true));
      assert_eq!(wanted("9", "333", "9", &rules(true)), Some(false));
   }
}
