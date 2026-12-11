//! Which messages get a banner, and the banner's text.

/// What is known about one incoming message.
pub struct Seen {
   pub mine:      bool,
   pub mentioned: bool,
   pub friend:    bool,
   pub direct:    bool,
   pub open:      bool,
   pub muted:     bool,
   pub blocked:   bool,
}

/// The plugin's switches.
pub struct Rules {
   pub friends:        bool,
   pub mentions:       bool,
   pub dms:            bool,
   pub show_in_active: bool,
   pub ignore_muted:   bool,
}

/// Whether `seen` gets a banner, in Equicord's order: mention, friend in a server, then DM.
pub fn wanted(seen: &Seen, rules: &Rules) -> bool {
   if seen.mine || (rules.ignore_muted && (seen.muted || seen.blocked)) {
      return false;
   }
   if seen.open && !rules.show_in_active {
      return false;
   }
   (rules.mentions && seen.mentioned)
      || (rules.friends && seen.friend && !seen.direct)
      || (rules.dms && seen.direct)
}

/// `content` with each `<@id>` and `<@!id>` of a mentioned person as `@name`, cut to `limit`
/// characters with "..." after.
pub fn format(content: &str, mentions: &[(String, String)], limit: usize) -> String {
   let mut text = content.to_owned();
   for (id, name) in mentions {
      text = text.replace(&format!("<@!{id}>"), &format!("@{name}"));
      text = text.replace(&format!("<@{id}>"), &format!("@{name}"));
   }
   if text.chars().count() > limit {
      let cut: String = text.chars().take(limit).collect();
      format!("{cut}...")
   } else {
      text
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn seen() -> Seen {
      Seen {
         mine:      false,
         mentioned: false,
         friend:    false,
         direct:    false,
         open:      false,
         muted:     false,
         blocked:   false,
      }
   }

   fn rules() -> Rules {
      Rules {
         friends:        false,
         mentions:       true,
         dms:            true,
         show_in_active: false,
         ignore_muted:   true,
      }
   }

   #[test]
   fn mentions_and_dms() {
      assert!(!wanted(&seen(), &rules()));
      assert!(wanted(&Seen { mentioned: true, ..seen() }, &rules()));
      assert!(wanted(&Seen { direct: true, ..seen() }, &rules()));
      assert!(!wanted(&Seen { direct: true, mine: true, ..seen() }, &rules()));
   }

   #[test]
   fn friends_only_in_servers() {
      let on = Rules { friends: true, dms: false, ..rules() };
      assert!(wanted(&Seen { friend: true, ..seen() }, &on));
      assert!(!wanted(&Seen { friend: true, direct: true, ..seen() }, &on));
   }

   #[test]
   fn muted_blocked_and_open() {
      let dm = Seen { direct: true, ..seen() };
      assert!(!wanted(&Seen { muted: true, ..dm }, &rules()));
      assert!(!wanted(&Seen { direct: true, blocked: true, ..seen() }, &rules()));
      assert!(wanted(&Seen { direct: true, muted: true, ..seen() }, &Rules { ignore_muted: false, ..rules() }));
      assert!(!wanted(&Seen { direct: true, open: true, ..seen() }, &rules()));
      assert!(wanted(&Seen { direct: true, open: true, ..seen() }, &Rules { show_in_active: true, ..rules() }));
   }

   #[test]
   fn formats_mentions_and_cuts() {
      let people = vec![("5".to_owned(), "amy".to_owned())];
      assert_eq!(format("hi <@5> and <@!5>", &people, 200), "hi @amy and @amy");
      assert_eq!(format("abcdef", &people, 3), "abc...");
   }
}
