//! Reads the favourite GIFs out of Discord's frecency settings blob. Std only, so it tests on the
//! host.

/// The most GIFs one account is read for, so a broken blob stays small.
pub const MAX_GIFS: usize = 10_000;

/// One favourite GIF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gif {
   /// What sending it posts, like a Tenor page.
   pub url:    String,
   /// The picture file itself, when Discord saved one.
   pub src:    String,
   pub width:  u64,
   pub height: u64,
   /// Discord's own order: higher was added later.
   pub order:  u64,
}

impl Gif {
   /// The link to copy: the picture file when `media` is set and known, else the sent link.
   #[must_use]
   pub fn link(&self, media: bool) -> &str {
      if media && !self.src.is_empty() { &self.src } else { &self.url }
   }

   /// The link a working check loads: the picture file when known, since that is what breaks.
   #[must_use]
   pub fn check_url(&self) -> &str {
      if self.src.is_empty() { &self.url } else { &self.src }
   }
}

/// One protobuf field: its number and value.
enum Field<'a> {
   Varint(u64),
   Bytes(&'a [u8]),
   Fixed,
}

fn varint(bytes: &[u8], at: &mut usize) -> Option<u64> {
   let mut value = 0_u64;
   for shift in (0..64).step_by(7) {
      let byte = *bytes.get(*at)?;
      *at += 1;
      value |= u64::from(byte & 0x7f) << shift;
      if byte < 0x80 {
         return Some(value);
      }
   }
   None
}

/// Every field of the message in `bytes`, stopping at the first broken one.
fn fields(bytes: &[u8]) -> Vec<(u64, Field<'_>)> {
   let mut out = Vec::new();
   let mut at = 0;
   while at < bytes.len() {
      let Some(key) = varint(bytes, &mut at) else { break };
      let field = match key & 7 {
         0 => {
            let Some(value) = varint(bytes, &mut at) else { break };
            Field::Varint(value)
         },
         1 => {
            at += 8;
            Field::Fixed
         },
         5 => {
            at += 4;
            Field::Fixed
         },
         2 => {
            let Some(len) = varint(bytes, &mut at) else { break };
            let Ok(len) = usize::try_from(len) else { break };
            let Some(value) = bytes.get(at..at.saturating_add(len)) else { break };
            at += len;
            Field::Bytes(value)
         },
         _ => break,
      };
      if at > bytes.len() {
         break;
      }
      out.push((key >> 3, field));
   }
   out
}

fn text(bytes: &[u8]) -> String {
   String::from_utf8_lossy(bytes).into_owned()
}

/// The favourite GIFs in a `FrecencyUserSettings` blob, or `None` when it has no GIF list at
/// all (a partial update about something else).
#[must_use]
pub fn favorites(settings: &[u8]) -> Option<Vec<Gif>> {
   let list = fields(settings).into_iter().find_map(|(number, field)| {
      match (number, field) {
         (2, Field::Bytes(list)) => Some(list),
         _ => None,
      }
   })?;
   let mut out = Vec::new();
   for (number, field) in fields(list) {
      let (1, Field::Bytes(entry)) = (number, field) else { continue };
      let mut gif = Gif {
         url:    String::new(),
         src:    String::new(),
         width:  0,
         height: 0,
         order:  0,
      };
      for (number, field) in fields(entry) {
         match (number, field) {
            (1, Field::Bytes(key)) => gif.url = text(key),
            (2, Field::Bytes(value)) => {
               for (number, field) in fields(value) {
                  match (number, field) {
                     (2, Field::Bytes(src)) => gif.src = text(src),
                     (3, Field::Varint(width)) => gif.width = width,
                     (4, Field::Varint(height)) => gif.height = height,
                     (5, Field::Varint(order)) => gif.order = order,
                     _ => {},
                  }
               }
            },
            _ => {},
         }
      }
      if !gif.url.trim().is_empty() {
         out.push(gif);
      }
      if out.len() >= MAX_GIFS {
         break;
      }
   }
   Some(out)
}

/// Sorts newest first, or oldest first, with ties by link so the order never jumps.
pub fn sort(gifs: &mut [Gif], newest_first: bool) {
   gifs.sort_by(|a, b| {
      let order = if newest_first { b.order.cmp(&a.order) } else { a.order.cmp(&b.order) };
      order.then_with(|| a.url.cmp(&b.url))
   });
}

/// One link per line.
#[must_use]
pub fn export<'a>(gifs: impl IntoIterator<Item = &'a Gif>, media: bool) -> String {
   gifs.into_iter().map(|gif| gif.link(media)).collect::<Vec<_>>().join("\n")
}

/// Whether a check's answer means the picture still loads.
#[must_use]
pub fn working(status: u16) -> bool {
   (200..400).contains(&status)
}

/// The page heading.
#[must_use]
pub fn heading(count: usize) -> String {
   match count {
      0 => "No favourite GIFs".to_owned(),
      1 => "1 favourite GIF".to_owned(),
      n => format!("{n} favourite GIFs"),
   }
}

/// `text` read as hex, as SQLite's `hex()` writes a blob.
#[must_use]
pub fn unhex(text: &str) -> Option<Vec<u8>> {
   let text = text.trim().as_bytes();
   if !text.len().is_multiple_of(2) {
      return None;
   }
   let digit = |byte: u8| (byte as char).to_digit(16);
   text
      .chunks(2)
      .map(|pair| u8::try_from(digit(pair[0])? * 16 + digit(pair[1])?).ok())
      .collect()
}

/// `text` read as standard base64, as Discord's settings endpoint sends the blob.
#[must_use]
pub fn base64(text: &str) -> Option<Vec<u8>> {
   let mut out = Vec::with_capacity(text.len() / 4 * 3);
   let mut buffer = 0_u32;
   let mut bits = 0;
   for byte in text.trim().bytes() {
      let value = match byte {
         b'A'..=b'Z' => byte - b'A',
         b'a'..=b'z' => byte - b'a' + 26,
         b'0'..=b'9' => byte - b'0' + 52,
         b'+' | b'-' => 62,
         b'/' | b'_' => 63,
         b'=' => break,
         b'\r' | b'\n' => continue,
         _ => return None,
      };
      buffer = (buffer << 6) | u32::from(value);
      bits += 6;
      if bits >= 8 {
         bits -= 8;
         out.push(u8::try_from((buffer >> bits) & 0xff).ok()?);
      }
   }
   Some(out)
}

/// A command name typed in settings, cleaned, or `None` when it cannot be one.
#[must_use]
pub fn command_name(raw: &str) -> Option<String> {
   let name = raw.trim().trim_start_matches('/').to_lowercase();
   let ok = (1..=32).contains(&name.chars().count())
      && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_');
   ok.then_some(name)
}

/// `text` cut to `most` characters with an ellipsis.
#[must_use]
pub fn cut(text: &str, most: usize) -> String {
   if text.chars().count() <= most {
      return text.to_owned();
   }
   let mut out: String = text.chars().take(most.saturating_sub(1)).collect();
   out.push('…');
   out
}

#[cfg(test)]
mod tests {
   use super::*;

   fn put_varint(out: &mut Vec<u8>, mut value: u64) {
      while value >= 0x80 {
         out.push(u8::try_from(value & 0x7f).unwrap() | 0x80);
         value >>= 7;
      }
      out.push(u8::try_from(value).unwrap());
   }

   fn put_bytes(out: &mut Vec<u8>, number: u64, bytes: &[u8]) {
      put_varint(out, number << 3 | 2);
      put_varint(out, bytes.len() as u64);
      out.extend_from_slice(bytes);
   }

   fn put_number(out: &mut Vec<u8>, number: u64, value: u64) {
      put_varint(out, number << 3);
      put_varint(out, value);
   }

   fn entry(url: &str, src: &str, order: u64) -> Vec<u8> {
      let mut gif = Vec::new();
      put_number(&mut gif, 1, 1);
      put_bytes(&mut gif, 2, src.as_bytes());
      put_number(&mut gif, 3, 498);
      put_number(&mut gif, 4, 280);
      put_number(&mut gif, 5, order);
      let mut out = Vec::new();
      put_bytes(&mut out, 1, url.as_bytes());
      put_bytes(&mut out, 2, &gif);
      out
   }

   fn blob() -> Vec<u8> {
      let mut list = Vec::new();
      let a = entry("https://tenor.com/view/a-1", "https://media.example/a.gif", 3);
      let c = entry("https://tenor.com/view/c-3", "https://media.example/c.mp4", 1);
      put_bytes(&mut list, 1, &a);
      put_bytes(&mut list, 1, &entry("https://tenor.com/view/b-2", "", 9));
      put_bytes(&mut list, 1, &c);
      put_number(&mut list, 2, 1);
      let mut out = Vec::new();
      put_bytes(&mut out, 1, b"\x08\x01");
      put_bytes(&mut out, 2, &list);
      put_bytes(&mut out, 3, b"\x08\x02");
      out
   }

   #[test]
   fn reads_every_favourite() {
      let gifs = favorites(&blob()).unwrap();
      assert_eq!(gifs.len(), 3);
      assert_eq!(gifs[0].url, "https://tenor.com/view/a-1");
      assert_eq!(gifs[0].src, "https://media.example/a.gif");
      assert_eq!((gifs[0].width, gifs[0].height, gifs[0].order), (498, 280, 3));
      assert_eq!(gifs[1].src, "");
      assert_eq!(favorites(b"\x0a\x02\x08\x01"), None);
      assert_eq!(favorites(&[0xff, 0xff]), None);
   }

   #[test]
   fn sorts_and_exports() {
      let mut gifs = favorites(&blob()).unwrap();
      sort(&mut gifs, true);
      assert_eq!(gifs.iter().map(|g| g.order).collect::<Vec<_>>(), [9, 3, 1]);
      assert_eq!(
         export(&gifs, true),
         "https://tenor.com/view/b-2\nhttps://media.example/a.gif\nhttps://media.example/c.mp4"
      );
      sort(&mut gifs, false);
      assert_eq!(export(&gifs, false).lines().next(), Some("https://tenor.com/view/c-3"));
      assert_eq!(gifs[2].check_url(), "https://tenor.com/view/b-2");
      assert_eq!(gifs[0].check_url(), "https://media.example/c.mp4");
   }

   #[test]
   fn decodes_text_forms() {
      assert_eq!(unhex("0A0b"), Some(vec![10, 11]));
      assert_eq!(unhex("0A0"), None);
      assert_eq!(base64("aGk="), Some(b"hi".to_vec()));
      assert_eq!(base64("a*"), None);
      let encoded = blob();
      let hex: String = encoded.iter().map(|b| format!("{b:02X}")).collect();
      assert_eq!(favorites(&unhex(&hex).unwrap()).unwrap().len(), 3);
   }

   #[test]
   fn small_helpers() {
      assert!(working(200) && working(304) && !working(404) && !working(500));
      assert_eq!(heading(0), "No favourite GIFs");
      assert_eq!(heading(1), "1 favourite GIF");
      assert_eq!(heading(704), "704 favourite GIFs");
      assert_eq!(command_name(" /SaveGifs "), Some("savegifs".to_owned()));
      assert_eq!(command_name("save gifs"), None);
      assert_eq!(cut("abcdef", 4), "abc…");
      assert_eq!(cut("abc", 4), "abc");
   }
}
