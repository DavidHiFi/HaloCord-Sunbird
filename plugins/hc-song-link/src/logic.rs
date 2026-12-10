//! Finding song links in text and naming the services song.link answers
//! with, with no Sunbird calls, so it tests on the host.

const HOSTS: &[&str] = &[
   "open.spotify.com/",
   "spotify.link/",
   "music.apple.com/",
   "tidal.com/",
   "listen.tidal.com/",
   "music.youtube.com/",
   "deezer.com/",
   "deezer.page.link/",
   "soundcloud.com/",
   "music.amazon.",
   "song.link/",
   "album.link/",
   "pandora.com/",
];

/// The song links in `text`, in order, without repeats.
#[must_use]
pub fn song_links(text: &str) -> Vec<String> {
   let mut found = Vec::new();
   for word in text.split(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '(' || c == ')') {
      let Some(start) = word.find("https://") else { continue };
      let link = word[start..].trim_end_matches(['.', ',', '!', '?', '|', '*', '_', '~']);
      let rest = &link["https://".len()..];
      let rest = rest.strip_prefix("www.").unwrap_or(rest);
      if HOSTS.iter().any(|host| rest.starts_with(host)) && !found.iter().any(|seen| seen == link) {
         found.push(link.to_owned());
      }
   }
   found
}

/// `text` encoded for a URL query.
#[must_use]
pub fn encode(text: &str) -> String {
   let mut out = String::with_capacity(text.len() * 3);
   for byte in text.bytes() {
      if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
         out.push(byte as char);
      } else {
         out.push_str(&format!("%{byte:02X}"));
      }
   }
   out
}

/// A readable name for one of song.link's platform keys.
#[must_use]
pub fn service(key: &str) -> String {
   match key {
      "spotify" => "Spotify",
      "appleMusic" => "Apple Music",
      "itunes" => "iTunes",
      "tidal" => "TIDAL",
      "youtube" => "YouTube",
      "youtubeMusic" => "YouTube Music",
      "deezer" => "Deezer",
      "soundcloud" => "SoundCloud",
      "amazonMusic" => "Amazon Music",
      "amazonStore" => "Amazon Store",
      "pandora" => "Pandora",
      "napster" => "Napster",
      "yandex" => "Yandex Music",
      "anghami" => "Anghami",
      "boomplay" => "Boomplay",
      "audiomack" => "Audiomack",
      "audius" => "Audius",
      "bandcamp" => "Bandcamp",
      other => return other.to_owned(),
   }
   .to_owned()
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn finds_links() {
      let text = "listen <https://open.spotify.com/track/abc?si=1> and https://www.tidal.com/track/9. also https://example.com/x https://open.spotify.com/track/abc?si=1";
      assert_eq!(song_links(text), vec![
         "https://open.spotify.com/track/abc?si=1".to_owned(),
         "https://www.tidal.com/track/9".to_owned(),
      ]);
      assert!(song_links("no links").is_empty());
   }

   #[test]
   fn encodes() {
      assert_eq!(encode("https://a.b/c?d=1&e"), "https%3A%2F%2Fa.b%2Fc%3Fd%3D1%26e");
   }

   #[test]
   fn names() {
      assert_eq!(service("appleMusic"), "Apple Music");
      assert_eq!(service("newThing"), "newThing");
   }
}
