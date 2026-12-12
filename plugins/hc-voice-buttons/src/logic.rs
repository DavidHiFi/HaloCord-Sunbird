//! Voice Buttons' logic: the people list, the words on it, and which button a press was.

/// The most people the box lists.
pub const MOST_SHOWN: usize = 50;

/// First tag of the DM buttons, one per row.
pub const DM_BASE: u32 = 1000;
/// First tag of the mute buttons, one per row.
pub const MUTE_BASE: u32 = 2000;
/// First tag of the name texts, one per row.
pub const NAME_BASE: u32 = 3000;

/// Someone in the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
   pub user:      u64,
   pub name:      String,
   pub speaking:  bool,
   pub muted:     bool,
   pub deafened:  bool,
   pub video:     bool,
   pub streaming: bool,
}

/// What a press on a row's button asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
   Dm(usize),
   Mute(usize),
}

/// Which row button `tag` is, if it is one.
#[must_use]
pub fn press(tag: u32) -> Option<Press> {
   let row = |base: u32| usize::try_from(tag - base).ok().filter(|row| *row < MOST_SHOWN);
   if (DM_BASE..MUTE_BASE).contains(&tag) {
      row(DM_BASE).map(Press::Dm)
   } else if (MUTE_BASE..NAME_BASE).contains(&tag) {
      row(MUTE_BASE).map(Press::Mute)
   } else {
      None
   }
}

/// The name shown while the real one is still being looked up.
#[must_use]
pub fn placeholder(user: u64) -> String {
   format!("User {user}")
}

/// Everyone but `me`, by name, at most [`MOST_SHOWN`], and how many more there were.
#[must_use]
pub fn rows(mut people: Vec<Person>, me: Option<u64>) -> (Vec<Person>, usize) {
   people.retain(|person| Some(person.user) != me);
   people.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.user.cmp(&b.user)));
   people.dedup_by_key(|person| person.user);
   let hidden = people.len().saturating_sub(MOST_SHOWN);
   people.truncate(MOST_SHOWN);
   (people, hidden)
}

/// What the voice engine says about someone, in a few words.
#[must_use]
pub fn status(person: &Person) -> String {
   let mut parts = Vec::new();
   if person.speaking {
      parts.push("speaking");
   }
   if person.deafened {
      parts.push("deafened");
   } else if person.muted {
      parts.push("muted");
   }
   if person.streaming {
      parts.push("streaming");
   } else if person.video {
      parts.push("camera on");
   }
   parts.join(", ")
}

/// The row's text: the name, then the status in brackets when there is one.
#[must_use]
pub fn line(person: &Person) -> String {
   match status(person).as_str() {
      "" => person.name.clone(),
      status => format!("{} ({status})", person.name),
   }
}

/// The label of a mute button, from whether they are muted for you now.
#[must_use]
pub const fn mute_label(muted_for_me: bool) -> &'static str {
   if muted_for_me { "Unmute for me" } else { "Mute for me" }
}

/// The box's title.
#[must_use]
pub fn title(count: usize) -> String {
   match count {
      1 => "In your call (1 person)".to_owned(),
      count => format!("In your call ({count} people)"),
   }
}

/// The note under the title.
#[must_use]
pub fn subtitle(hidden: usize) -> String {
   let base = "Mute only changes what you hear, on this device.";
   if hidden == 0 { base.to_owned() } else { format!("{base} {hidden} more not shown.") }
}

/// The JSON body that asks Discord for the DM with `user`.
#[must_use]
pub fn dm_body(user: u64) -> String {
   format!("{{\"recipient_id\":\"{user}\"}}")
}

#[cfg(test)]
mod tests {
   use super::*;

   fn person(user: u64, name: &str) -> Person {
      Person {
         user,
         name: name.to_owned(),
         speaking: false,
         muted: false,
         deafened: false,
         video: false,
         streaming: false,
      }
   }

   #[test]
   fn reads_presses() {
      assert_eq!(press(DM_BASE), Some(Press::Dm(0)));
      assert_eq!(press(DM_BASE + 49), Some(Press::Dm(49)));
      assert_eq!(press(DM_BASE + 50), None);
      assert_eq!(press(MUTE_BASE + 3), Some(Press::Mute(3)));
      assert_eq!(press(MUTE_BASE + 50), None);
      assert_eq!(press(NAME_BASE), None);
      assert_eq!(press(5), None);
   }

   #[test]
   fn leaves_out_me_and_sorts() {
      let people = vec![person(3, "zed"), person(1, "Me"), person(2, "amy"), person(2, "amy")];
      let (shown, hidden) = rows(people, Some(1));
      assert_eq!(shown.iter().map(|p| p.user).collect::<Vec<_>>(), vec![2, 3]);
      assert_eq!(hidden, 0);
   }

   #[test]
   fn caps_the_list() {
      let people: Vec<Person> = (0..60).map(|n| person(n + 10, &format!("p{n:02}"))).collect();
      let (shown, hidden) = rows(people, None);
      assert_eq!(shown.len(), MOST_SHOWN);
      assert_eq!(hidden, 10);
      assert!(subtitle(hidden).contains("10 more"));
      assert!(!subtitle(0).contains("more"));
   }

   #[test]
   fn describes_people() {
      let mut one = person(1, "Amy");
      assert_eq!(line(&one), "Amy");
      one.speaking = true;
      one.deafened = true;
      one.muted = true;
      one.video = true;
      assert_eq!(line(&one), "Amy (speaking, deafened, camera on)");
      one.streaming = true;
      assert_eq!(status(&one), "speaking, deafened, streaming");
   }

   #[test]
   fn words() {
      assert_eq!(mute_label(false), "Mute for me");
      assert_eq!(mute_label(true), "Unmute for me");
      assert_eq!(title(1), "In your call (1 person)");
      assert_eq!(title(3), "In your call (3 people)");
      assert_eq!(placeholder(7), "User 7");
      assert_eq!(dm_body(5), "{\"recipient_id\":\"5\"}");
   }
}
