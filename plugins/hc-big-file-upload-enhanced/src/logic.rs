//! Big file upload enhanced's logic: the request Catbox and Litterbox take, reading their
//! answer, and how the link is written into chat.

/// Where a file goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
   /// Kept for good, up to 200 MB.
   Catbox,
   /// Kept for `time` (`1h`, `12h`, `24h` or `72h`), up to 1 GB.
   Litterbox(&'static str),
}

impl Host {
   #[must_use]
   pub fn url(self) -> &'static str {
      match self {
         Host::Catbox => "https://catbox.moe/user/api.php",
         Host::Litterbox(_) => "https://litterbox.catbox.moe/resources/internals/api.php",
      }
   }

   #[must_use]
   pub fn name(self) -> &'static str {
      match self {
         Host::Catbox => "Catbox",
         Host::Litterbox(_) => "Litterbox",
      }
   }

   /// The most a file may be, in bytes.
   #[must_use]
   pub fn limit(self) -> u64 {
      match self {
         Host::Catbox => 200 << 20,
         Host::Litterbox(_) => 1 << 30,
      }
   }

   /// The host's keep time in words, or none when it keeps files for good.
   #[must_use]
   pub fn keep_name(self) -> Option<&'static str> {
      match self {
         Host::Catbox => None,
         Host::Litterbox("1h") => Some("1 hour"),
         Host::Litterbox("12h") => Some("12 hours"),
         Host::Litterbox("24h") => Some("24 hours"),
         Host::Litterbox(_) => Some("72 hours"),
      }
   }

   /// Whether `link` is a file link this host hands out.
   #[must_use]
   pub fn gave(self, link: &str) -> bool {
      let prefix = match self {
         Host::Catbox => "https://files.catbox.moe/",
         Host::Litterbox(_) => "https://litter.catbox.moe/",
      };
      // One file name, like `abc123.png`: nothing else on the host counts.
      link.strip_prefix(prefix).is_some_and(|name| {
         !name.is_empty()
            && name.chars().any(|letter| letter.is_ascii_alphanumeric())
            && name.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-' | '_'))
            && !name.starts_with('.')
      })
   }
}

/// A boundary that appears nowhere in `bytes`.
#[must_use]
pub fn boundary(bytes: &[u8], seed: u64) -> String {
   let mut seed = seed;
   loop {
      let candidate = format!("----hcbigfileenhanced{seed:016x}");
      if !bytes.windows(candidate.len()).any(|window| window == candidate.as_bytes()) {
         return candidate;
      }
      seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
   }
}

/// `name` safe inside a quoted multipart header.
fn header_name(name: &str) -> String {
   let cleaned: String =
      name.chars().map(|letter| if letter.is_control() || matches!(letter, '"' | '\\') { '_' } else { letter }).collect();
   if cleaned.is_empty() { "file".to_owned() } else { cleaned }
}

/// The multipart form body for uploading `bytes` as `filename` to `host`, with its boundary.
#[must_use]
pub fn form(host: Host, filename: &str, content_type: &str, bytes: &[u8], seed: u64) -> (String, Vec<u8>) {
   let boundary = boundary(bytes, seed);
   let mut body = Vec::with_capacity(bytes.len() + 512);
   let mut field = |name: &str, value: &str| {
      body.extend_from_slice(
         format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes(),
      );
   };
   field("reqtype", "fileupload");
   if let Host::Litterbox(time) = host {
      field("time", time);
   }
   let content_type = if content_type.is_empty() { "application/octet-stream" } else { content_type };
   body.extend_from_slice(
      format!(
         "--{boundary}\r\nContent-Disposition: form-data; name=\"fileToUpload\"; filename=\"{}\"\r\n\
          Content-Type: {content_type}\r\n\r\n",
         header_name(filename)
      )
      .as_bytes(),
   );
   body.extend_from_slice(bytes);
   body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
   (boundary, body)
}

/// The link in a host's answer, or why there is none.
pub fn link(host: Host, status: u16, answer: &[u8]) -> Result<String, String> {
   let text = String::from_utf8_lossy(answer);
   let text = text.trim();
   if (200..300).contains(&status) && host.gave(text) {
      return Ok(text.to_owned());
   }
   let reason: String = text.chars().take(120).collect();
   Err(format!("{} answered {status}: {}", host.name(), if reason.is_empty() { "nothing" } else { &reason }))
}

/// How the link goes into chat: wrapped in `< >` when its preview should not show. An image
/// link keeps its preview when `image_previews` is set.
#[must_use]
pub fn link_text(link: &str, content_type: &str, wrap: bool, image_previews: bool) -> String {
   let image = content_type.starts_with("image/");
   if wrap && !(image && image_previews) { format!("<{link}>") } else { link.to_owned() }
}

/// `bytes` as a size people read, like `12.4 MB`.
#[must_use]
pub fn size(bytes: u64) -> String {
   #[expect(clippy::cast_precision_loss, reason = "a size shown to one decimal")]
   let megabytes = bytes as f64 / f64::from(1u32 << 20);
   if megabytes >= 1.0 { format!("{megabytes:.1} MB") } else { format!("{} KB", bytes.div_ceil(1024)) }
}

/// The line shown before an upload: what goes where, for how long, and how big it is.
#[must_use]
pub fn summary(host: Host, filename: &str, bytes: u64) -> String {
   let kept = match host.keep_name() {
      Some(time) => format!("for {time}"),
      None => "for good".to_owned(),
   };
   format!(
      "{filename} ({}) goes to {}, kept {kept}. Anyone with the link can download it.",
      size(bytes),
      host.name()
   )
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn builds_the_form() {
      let (boundary, body) = form(Host::Litterbox("72h"), "a \"b\".png", "image/png", b"PNG", 1);
      let text = String::from_utf8(body).unwrap();
      assert!(text.starts_with(&format!(
         "--{boundary}\r\nContent-Disposition: form-data; name=\"reqtype\"\r\n\r\nfileupload\r\n"
      )));
      assert!(text.contains("name=\"time\"\r\n\r\n72h\r\n"));
      assert!(text.contains("name=\"fileToUpload\"; filename=\"a _b_.png\"\r\nContent-Type: image/png\r\n\r\nPNG\r\n"));
      assert!(text.ends_with(&format!("--{boundary}--\r\n")));
      let (_, catbox) = form(Host::Catbox, "x", "", b"1", 1);
      let catbox = String::from_utf8(catbox).unwrap();
      assert!(!catbox.contains("name=\"time\""));
      assert!(catbox.contains("Content-Type: application/octet-stream"));
   }

   #[test]
   fn boundary_never_in_the_file() {
      let first = boundary(b"", 7);
      let tricky = first.clone().into_bytes();
      assert_ne!(boundary(&tricky, 7), first);
   }

   #[test]
   fn reads_answers() {
      assert_eq!(
         link(Host::Catbox, 200, b"https://files.catbox.moe/abc.png\n"),
         Ok("https://files.catbox.moe/abc.png".to_owned())
      );
      assert_eq!(
         link(Host::Litterbox("1h"), 200, b"https://litter.catbox.moe/x.mp4"),
         Ok("https://litter.catbox.moe/x.mp4".to_owned())
      );
      assert!(link(Host::Catbox, 200, b"https://litter.catbox.moe/x.mp4").is_err());
      assert!(link(Host::Catbox, 412, b"File too large").unwrap_err().contains("412: File too large"));
      assert!(link(Host::Catbox, 200, b"https://files.catbox.moe/").is_err());
      assert!(link(Host::Catbox, 200, b"<html>error</html>").is_err());
      for bad in [
         "https://files.catbox.moe/#fragment",
         "https://files.catbox.moe/a/b.png",
         "https://files.catbox.moe/..",
         "https://files.catbox.moe/a.png?x=1",
         "https://files.catbox.moe/.png",
         "https://files.catbox.moe.evil/a.png",
      ] {
         assert!(link(Host::Catbox, 200, bad.as_bytes()).is_err(), "{bad}");
      }
   }

   #[test]
   fn wraps_links_by_choice() {
      let link = "https://files.catbox.moe/a.png";
      assert_eq!(link_text(link, "image/png", false, true), link);
      assert_eq!(link_text(link, "image/png", true, true), link);
      assert_eq!(link_text(link, "image/png", true, false), format!("<{link}>"));
      assert_eq!(link_text(link, "video/mp4", true, true), format!("<{link}>"));
      assert_eq!(link_text(link, "", true, false), format!("<{link}>"));
   }

   #[test]
   fn sizes() {
      assert_eq!(size(500), "1 KB");
      assert_eq!(size(12 * 1024 * 1024 + 400 * 1024), "12.4 MB");
      assert_eq!(Host::Catbox.limit(), 209_715_200);
   }

   #[test]
   fn summaries_say_where_and_how_long() {
      assert_eq!(
         summary(Host::Catbox, "a.zip", 2 << 20),
         "a.zip (2.0 MB) goes to Catbox, kept for good. Anyone with the link can download it."
      );
      assert_eq!(
         summary(Host::Litterbox("12h"), "b.mp4", 3 << 20),
         "b.mp4 (3.0 MB) goes to Litterbox, kept for 12 hours. Anyone with the link can download it."
      );
      assert_eq!(Host::Litterbox("72h").keep_name(), Some("72 hours"));
      assert_eq!(Host::Catbox.keep_name(), None);
   }
}
