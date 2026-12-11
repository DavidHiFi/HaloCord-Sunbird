//! Which links an activity holds, kept apart so it can be tested on the host.

use std::collections::HashMap;

/// Most people whose links are remembered at once.
pub const MOST_PEOPLE: usize = 5000;

/// One activity button as the gateway sends it: someone else's carry only a label, your own
/// carry the link too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Button {
   pub label: String,
   pub url:   Option<String>,
}

/// The parts of one activity this plugin reads.
#[derive(Clone, Debug, Default)]
pub struct Activity {
   pub kind:    u64,
   pub name:    String,
   pub details: Option<String>,
   pub url:     Option<String>,
   pub sync_id: Option<String>,
   pub session: Option<String>,
   pub app:     Option<u64>,
   pub buttons: Vec<Button>,
}

/// Where a link comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
   /// Known already.
   Url(String),
   /// Button `index` of an activity, read from Discord's activity metadata when picked.
   Button { user: u64, session: String, app: u64, index: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
   pub label:  String,
   pub target: Target,
}

/// Which kinds of link to offer.
#[derive(Clone, Copy)]
pub struct Wanted {
   pub buttons: bool,
   pub streams: bool,
   pub songs:   bool,
}

/// Only web links are copied, so a status can't hand over a `file:` or script link.
#[must_use]
pub fn web(url: &str) -> bool {
   let lower = url.trim().to_ascii_lowercase();
   lower.starts_with("https://") || lower.starts_with("http://")
}

/// Every link in `activities`, in the order Discord shows them.
#[must_use]
pub fn links(user: u64, activities: &[Activity], wanted: Wanted) -> Vec<Link> {
   let mut out = Vec::new();
   for activity in activities {
      if wanted.streams
         && activity.kind == 1
         && let Some(url) = activity.url.as_deref().filter(|url| web(url))
      {
         let label = activity.details.as_deref().filter(|text| !text.is_empty()).unwrap_or(&activity.name);
         out.push(Link { label: format!("Stream: {label}"), target: Target::Url(url.to_owned()) });
      }
      if wanted.songs
         && activity.kind == 2
         && activity.name.eq_ignore_ascii_case("spotify")
         && let Some(track) = activity.sync_id.as_deref().filter(|id| id.chars().all(char::is_alphanumeric) && !id.is_empty())
      {
         let song = activity.details.as_deref().unwrap_or("Song");
         out.push(Link {
            label:  format!("Spotify: {song}"),
            target: Target::Url(format!("https://open.spotify.com/track/{track}")),
         });
      }
      if !wanted.buttons {
         continue;
      }
      for (index, button) in activity.buttons.iter().enumerate() {
         let label = format!("{}: {}", activity.name, button.label);
         if let Some(url) = button.url.as_deref().filter(|url| web(url)) {
            out.push(Link { label, target: Target::Url(url.to_owned()) });
         } else if let (Some(session), Some(app)) = (&activity.session, activity.app) {
            out.push(Link { label, target: Target::Button { user, session: session.clone(), app, index } });
         }
      }
   }
   out
}

/// The metadata path that holds an activity's button links.
#[must_use]
pub fn metadata_path(user: u64, session: &str, app: u64) -> String {
   format!("/users/{user}/sessions/{session}/activities/{app}/metadata")
}

/// The remembered links, per person, with a cap so the map never grows without end.
#[derive(Default)]
pub struct Cache {
   people: HashMap<u64, Vec<Link>>,
}

impl Cache {
   pub fn put(&mut self, user: u64, links: Vec<Link>) {
      if links.is_empty() {
         self.people.remove(&user);
         return;
      }
      if self.people.len() >= MOST_PEOPLE && !self.people.contains_key(&user) {
         // Drop an arbitrary entry; a fresh presence brings it back.
         if let Some(&old) = self.people.keys().next() {
            self.people.remove(&old);
         }
      }
      self.people.insert(user, links);
   }

   #[must_use]
   pub fn get(&self, user: u64) -> &[Link] {
      self.people.get(&user).map_or(&[], Vec::as_slice)
   }

   pub fn clear(&mut self) {
      self.people.clear();
   }

   #[cfg(test)]
   #[must_use]
   pub fn len(&self) -> usize {
      self.people.len()
   }

   #[cfg(test)]
   #[must_use]
   pub fn is_empty(&self) -> bool {
      self.people.is_empty()
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   const ALL: Wanted = Wanted { buttons: true, streams: true, songs: true };

   fn game() -> Activity {
      Activity {
         kind: 0,
         name: "Minecraft".to_owned(),
         session: Some("abc".to_owned()),
         app: Some(42),
         buttons: vec![Button { label: "Join".to_owned(), url: None }, Button {
            label: "Site".to_owned(),
            url:   Some("https://example.com".to_owned()),
         }],
         ..Activity::default()
      }
   }

   #[test]
   fn buttons_without_links_point_at_metadata() {
      let found = links(7, &[game()], ALL);
      assert_eq!(found.len(), 2);
      assert_eq!(found[0].label, "Minecraft: Join");
      assert_eq!(found[0].target, Target::Button { user: 7, session: "abc".to_owned(), app: 42, index: 0 });
      assert_eq!(found[1].target, Target::Url("https://example.com".to_owned()));
   }

   #[test]
   fn button_without_session_is_skipped() {
      let mut activity = game();
      activity.session = None;
      let found = links(7, &[activity], ALL);
      assert_eq!(found.len(), 1);
   }

   #[test]
   fn stream_and_song() {
      let stream = Activity {
         kind: 1,
         name: "Twitch".to_owned(),
         details: Some("Speedrun".to_owned()),
         url: Some("https://twitch.tv/someone".to_owned()),
         ..Activity::default()
      };
      let song = Activity {
         kind: 2,
         name: "Spotify".to_owned(),
         details: Some("Blinding Lights".to_owned()),
         sync_id: Some("0VjIjW4GlUZAMYd2vXMi3b".to_owned()),
         ..Activity::default()
      };
      let found = links(1, &[stream, song], ALL);
      assert_eq!(found[0].label, "Stream: Speedrun");
      assert_eq!(found[1].target, Target::Url("https://open.spotify.com/track/0VjIjW4GlUZAMYd2vXMi3b".to_owned()));
   }

   #[test]
   fn kinds_can_be_turned_off() {
      let found = links(1, &[game()], Wanted { buttons: false, streams: true, songs: true });
      assert!(found.is_empty());
   }

   #[test]
   fn odd_links_are_refused() {
      assert!(!web("javascript:alert(1)"));
      assert!(!web("file:///c:/x"));
      assert!(web("HTTPS://x.y"));
      let mut activity = game();
      activity.buttons[1].url = Some("javascript:x".to_owned());
      activity.session = None;
      assert!(links(1, &[activity], ALL).is_empty());
   }

   #[test]
   fn bad_track_id_is_skipped() {
      let song = Activity { kind: 2, name: "Spotify".to_owned(), sync_id: Some("../x".to_owned()), ..Activity::default() };
      assert!(links(1, &[song], ALL).is_empty());
   }

   #[test]
   fn cache_forgets_empty_and_caps() {
      let mut cache = Cache::default();
      cache.put(1, links(1, &[game()], ALL));
      assert_eq!(cache.get(1).len(), 2);
      cache.put(1, Vec::new());
      assert!(cache.get(1).is_empty());
      for user in 0..(MOST_PEOPLE as u64 + 10) {
         cache.put(user, links(user, &[game()], ALL));
      }
      assert_eq!(cache.len(), MOST_PEOPLE);
   }

   #[test]
   fn metadata_route() {
      assert_eq!(metadata_path(1, "s", 2), "/users/1/sessions/s/activities/2/metadata");
   }
}
