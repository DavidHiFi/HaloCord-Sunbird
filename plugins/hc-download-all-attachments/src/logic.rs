//! Which attachments of a message count and the words around them, with no Sunbird calls, so it
//! tests on the host.

const MEDIA: [&str; 3] = ["image/", "video/", "audio/"];
const MEDIA_ENDINGS: [&str; 16] = [
   "png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "mp4", "webm", "mov", "mkv", "mp3", "ogg",
   "wav", "flac", "m4a",
];

/// One attachment as the message has it.
#[derive(Clone, Debug, Default)]
pub struct File {
   pub name:  String,
   /// Discord's content type, like `image/png`, when it sent one.
   pub kind:  Option<String>,
   pub url:   Option<String>,
   pub proxy: Option<String>,
}

impl File {
   /// Whether it is a picture, video or sound, by its content type or else its file ending.
   #[must_use]
   pub fn media(&self) -> bool {
      if let Some(kind) = &self.kind {
         let kind = kind.to_ascii_lowercase();
         return MEDIA.iter().any(|start| kind.starts_with(start));
      }
      self
         .name
         .rsplit_once('.')
         .is_some_and(|(_, ending)| MEDIA_ENDINGS.contains(&ending.to_ascii_lowercase().as_str()))
   }

   /// The link to open: the original file, or Discord's media proxy when `proxy` is set. Falls
   /// back to the other when the preferred one is missing.
   #[must_use]
   pub fn link(&self, proxy: bool) -> Option<&str> {
      let (first, second) = if proxy { (&self.proxy, &self.url) } else { (&self.url, &self.proxy) };
      first.as_deref().or(second.as_deref()).filter(|link| !link.is_empty())
   }
}

/// The links to fetch from `files`: media only unless `all_types` is set.
#[must_use]
pub fn links(files: &[File], all_types: bool, proxy: bool) -> Vec<String> {
   files
      .iter()
      .filter(|file| all_types || file.media())
      .filter_map(|file| file.link(proxy))
      .map(str::to_owned)
      .collect()
}

/// The pause between opening links, from the setting, kept between 0 and 5 seconds.
#[must_use]
pub fn delay(ms: f64) -> u32 {
   #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped")]
   let ms = ms.clamp(0.0, 5000.0) as u32;
   ms
}

/// `count` with `word`, plural when it is not one.
#[must_use]
pub fn plural(count: usize, word: &str) -> String {
   let ending = if count == 1 { "" } else { "s" };
   format!("{count} {word}{ending}")
}

#[cfg(test)]
mod tests {
   use super::*;

   fn file(name: &str, kind: Option<&str>) -> File {
      File {
         name:  name.to_owned(),
         kind:  kind.map(str::to_owned),
         url:   Some(format!("https://cdn.discordapp.com/{name}")),
         proxy: Some(format!("https://media.discordapp.net/{name}")),
      }
   }

   #[test]
   fn media_by_type_then_ending() {
      assert!(file("a.bin", Some("image/png")).media());
      assert!(!file("a.png", Some("application/zip")).media());
      assert!(file("clip.MP4", None).media());
      assert!(!file("setup.exe", None).media());
      assert!(!file("noending", None).media());
   }

   #[test]
   fn media_only_unless_all_types() {
      let files = [file("a.png", None), file("b.zip", None)];
      assert_eq!(links(&files, false, false), ["https://cdn.discordapp.com/a.png"]);
      assert_eq!(links(&files, true, true).len(), 2);
      assert_eq!(links(&files, false, true), ["https://media.discordapp.net/a.png"]);
   }

   #[test]
   fn falls_back_to_the_other_link() {
      let only_proxy = File {
         name:  "a.png".to_owned(),
         kind:  None,
         url:   None,
         proxy: Some("p".to_owned()),
      };
      assert_eq!(only_proxy.link(false), Some("p"));
      assert_eq!(File::default().link(true), None);
   }

   #[test]
   fn words() {
      assert_eq!(plural(1, "attachment"), "1 attachment");
      assert_eq!(plural(3, "attachment"), "3 attachments");
      assert_eq!(delay(-1.0), 0);
      assert_eq!(delay(9e9), 5000);
   }
}
