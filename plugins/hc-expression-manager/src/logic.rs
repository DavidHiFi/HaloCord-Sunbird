//! Finding custom emojis in a message, which servers take them, and the upload body, with no
//! Sunbird calls, so it tests on the host.

/// Discord's permission bits that let someone add emojis to a server.
const ADMINISTRATOR: u64 = 1 << 3;
const MANAGE_EXPRESSIONS: u64 = 1 << 30;
const CREATE_EXPRESSIONS: u64 = 1 << 43;

/// A custom emoji written in a message as `<:name:id>` or `<a:name:id>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emoji {
   pub name:     String,
   pub id:       u64,
   pub animated: bool,
}

impl Emoji {
   /// The picture on Discord's CDN, a GIF when animated and `keep_animated` is set.
   #[must_use]
   pub fn url(&self, keep_animated: bool, size: u32) -> String {
      let ending = if self.animated && keep_animated { "gif" } else { "png" };
      format!("https://cdn.discordapp.com/emojis/{}.{ending}?size={size}&quality=lossless", self.id)
   }
}

/// Every custom emoji in `content`, each once, in the order they first show.
#[must_use]
pub fn emojis(content: &str) -> Vec<Emoji> {
   let mut found: Vec<Emoji> = Vec::new();
   let mut rest = content;
   while let Some(start) = rest.find('<') {
      rest = &rest[start + 1..];
      let Some(end) = rest.find('>') else { break };
      if let Some(emoji) = one(&rest[..end])
         && !found.iter().any(|seen| seen.id == emoji.id)
      {
         found.push(emoji);
      }
   }
   found
}

fn one(inner: &str) -> Option<Emoji> {
   let (animated, inner) = match inner.strip_prefix("a:") {
      Some(rest) => (true, rest),
      None => (false, inner.strip_prefix(':')?),
   };
   let (name, id) = inner.split_once(':')?;
   let valid = (2..=32).contains(&name.len())
      && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
   if !valid {
      return None;
   }
   Some(Emoji {
      name: name.to_owned(),
      id: id.parse().ok()?,
      animated,
   })
}

/// Whether `permissions` (Discord's number for one server) lets you add emojis there.
#[must_use]
pub fn can_add(owner: bool, permissions: u64) -> bool {
   owner || permissions & (ADMINISTRATOR | MANAGE_EXPRESSIONS | CREATE_EXPRESSIONS) != 0
}

/// The name to upload as: `prefix` then `name`, letters, digits and `_` only, 2 to 32 long.
#[must_use]
pub fn upload_name(prefix: &str, name: &str) -> String {
   let mut out: String = format!("{prefix}{name}")
      .chars()
      .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
      .take(32)
      .collect();
   while out.len() < 2 {
      out.push('_');
   }
   out
}

/// The body for `POST /guilds/{id}/emojis`.
#[must_use]
pub fn create_body(name: &str, animated: bool, bytes: &[u8]) -> String {
   let kind = if animated { "gif" } else { "png" };
   format!(
      "{{\"name\":{},\"image\":\"data:image/{kind};base64,{}\"}}",
      quote(name),
      base64(bytes)
   )
}

/// Standard base64 with padding.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
   const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
   let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
   for chunk in bytes.chunks(3) {
      let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
      let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
      for (index, shift) in [18, 12, 6, 0].into_iter().enumerate() {
         if index <= chunk.len() {
            out.push(char::from(TABLE[((n >> shift) & 63) as usize]));
         } else {
            out.push('=');
         }
      }
   }
   out
}

/// `text` as a JSON string.
#[must_use]
pub fn quote(text: &str) -> String {
   let mut out = String::with_capacity(text.len() + 2);
   out.push('"');
   for c in text.chars() {
      match c {
         '"' => out.push_str("\\\""),
         '\\' => out.push_str("\\\\"),
         '\n' => out.push_str("\\n"),
         '\r' => out.push_str("\\r"),
         '\t' => out.push_str("\\t"),
         c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
         c => out.push(c),
      }
   }
   out.push('"');
   out
}

/// Words for a failed upload, from Discord's status and its own error code.
#[must_use]
pub fn failure(status: u16, code: Option<i64>) -> String {
   match (status, code) {
      (_, Some(30008)) => "that server has no emoji slots left".to_owned(),
      (_, Some(50045)) => "the picture is too big for an emoji".to_owned(),
      (403, _) => "you can't add emojis there".to_owned(),
      (429, _) => "Discord asked to slow down, try again in a moment".to_owned(),
      (status, _) => format!("Discord said {status}"),
   }
}

/// The picture size from the setting: a power of two from 16 to 4096, as Discord's CDN takes.
#[must_use]
pub fn image_size(px: f64) -> u32 {
   #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped")]
   let px = px.clamp(16.0, 4096.0) as u32;
   px.next_power_of_two().min(4096)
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

   #[test]
   fn finds_each_emoji_once() {
      let text = "hi <:wave:123> <a:party_cat:456> <:wave:123> <@789> <:x:1> <:bad name:2>";
      let found = emojis(text);
      assert_eq!(found, [
         Emoji {
            name:     "wave".to_owned(),
            id:       123,
            animated: false,
         },
         Emoji {
            name:     "party_cat".to_owned(),
            id:       456,
            animated: true,
         },
      ]);
      assert!(emojis("no emoji <here").is_empty());
   }

   #[test]
   fn cdn_link() {
      let emoji = Emoji {
         name:     "a".to_owned(),
         id:       9,
         animated: true,
      };
      let gif = "https://cdn.discordapp.com/emojis/9.gif?size=128&quality=lossless";
      assert_eq!(emoji.url(true, 128), gif);
      assert!(emoji.url(false, 64).contains("9.png?size=64"));
   }

   #[test]
   fn permissions() {
      assert!(can_add(true, 0));
      assert!(can_add(false, 1 << 3));
      assert!(can_add(false, 1 << 30));
      assert!(can_add(false, 1 << 43));
      assert!(!can_add(false, (1 << 11) | (1 << 10)));
   }

   #[test]
   fn names_and_body() {
      assert_eq!(upload_name("", "wave"), "wave");
      assert_eq!(upload_name("x-", "wave"), "xwave");
      assert_eq!(upload_name("", "a"), "a_");
      assert_eq!(upload_name("", &"z".repeat(40)).len(), 32);
      let body = r#"{"name":"hi","image":"data:image/png;base64,Zm9v"}"#;
      assert_eq!(create_body("hi", false, b"foo"), body);
      assert_eq!(base64(b"fo"), "Zm8=");
   }

   #[test]
   fn failure_words() {
      assert_eq!(failure(400, Some(30008)), "that server has no emoji slots left");
      assert_eq!(failure(403, None), "you can't add emojis there");
      assert_eq!(failure(500, None), "Discord said 500");
   }

   #[test]
   fn sizes_and_words() {
      assert_eq!(image_size(128.0), 128);
      assert_eq!(image_size(100.0), 128);
      assert_eq!(image_size(-5.0), 16);
      assert_eq!(image_size(99_999.0), 4096);
      assert_eq!(plural(1, "emoji"), "1 emoji");
      assert_eq!(plural(3, "emoji"), "3 emojis");
   }
}
