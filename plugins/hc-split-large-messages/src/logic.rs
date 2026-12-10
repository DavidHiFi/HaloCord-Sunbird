/// Where a long message may be cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
   Newlines,
   Spaces,
   Characters,
}

/// Discord counts message length in UTF-16 units, as JavaScript does.
pub fn length(text: &str) -> usize {
   text.encode_utf16().count()
}

/// Splits `content` into pieces of at most `limit` UTF-16 units, preferring to cut after a line
/// break (or a space) the way the original does. Never cuts inside a character.
pub fn split(content: &str, limit: usize, mode: Mode) -> Vec<String> {
   if limit == 0 {
      return Vec::new();
   }
   let mut chunks = Vec::new();
   let mut rest = content;
   while length(rest) > limit {
      let mut fits = 0;
      let mut units = 0;
      for (index, ch) in rest.char_indices() {
         if units + ch.len_utf16() > limit {
            break;
         }
         units += ch.len_utf16();
         fits = index + ch.len_utf8();
      }
      if fits == 0 {
         fits = rest.chars().next().map_or(rest.len(), char::len_utf8);
      }
      let head = &rest[..fits];
      let boundary = |mark: char| head.rfind(mark).filter(|&at| at > 0).map(|at| at + 1);
      let cut = match mode {
         Mode::Characters => fits,
         Mode::Spaces => boundary(' ').unwrap_or(fits),
         Mode::Newlines => boundary('\n').or_else(|| boundary(' ')).unwrap_or(fits),
      };
      chunks.push(rest[..cut].to_owned());
      rest = &rest[cut..];
   }
   if !rest.is_empty() {
      chunks.push(rest.to_owned());
   }
   chunks
}

/// The JSON body that sends `content` as a message.
pub fn message_body(content: &str) -> String {
   let mut out = String::with_capacity(content.len() + 16);
   out.push_str("{\"content\":\"");
   for ch in content.chars() {
      match ch {
         '"' => out.push_str("\\\""),
         '\\' => out.push_str("\\\\"),
         '\n' => out.push_str("\\n"),
         '\r' => out.push_str("\\r"),
         '\t' => out.push_str("\\t"),
         ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
         ch => out.push(ch),
      }
   }
   out.push_str("\"}");
   out
}

/// Seconds to wait from a rate limit reply (`{"retry_after": 4.2, ...}`).
pub fn retry_after(body: &str) -> Option<f64> {
   let at = body.find("\"retry_after\"")? + "\"retry_after\"".len();
   let rest = body[at..].trim_start().strip_prefix(':')?.trim_start();
   let end = rest.find(|ch: char| !(ch.is_ascii_digit() || ch == '.')).unwrap_or(rest.len());
   rest[..end].parse().ok()
}

#[cfg(test)]
mod tests {
   use super::{
      Mode,
      length,
      message_body,
      retry_after,
      split,
   };

   #[test]
   fn short_stays_whole() {
      assert_eq!(split("hi", 10, Mode::Newlines), vec!["hi"]);
   }

   #[test]
   fn prefers_newlines_then_spaces() {
      assert_eq!(split("aaa\nbbb ccc", 8, Mode::Newlines), vec!["aaa\n", "bbb ccc"]);
      assert_eq!(split("aaa bbb ccc", 8, Mode::Newlines), vec!["aaa bbb ", "ccc"]);
      assert_eq!(split("aaa bbb ccc", 8, Mode::Spaces), vec!["aaa bbb ", "ccc"]);
      assert_eq!(split("abcdefghij", 4, Mode::Newlines), vec!["abcd", "efgh", "ij"]);
      assert_eq!(split("abc def", 4, Mode::Characters), vec!["abc ", "def"]);
   }

   #[test]
   fn every_piece_fits_and_nothing_is_lost() {
      let text = "😀 word\n".repeat(700);
      let chunks = split(&text, 2000, Mode::Newlines);
      assert!(chunks.iter().all(|chunk| length(chunk) <= 2000));
      assert_eq!(chunks.concat(), text);
   }

   #[test]
   fn json_and_rate_limits() {
      assert_eq!(message_body("a\"b\\\n"), r#"{"content":"a\"b\\\n"}"#);
      assert_eq!(retry_after(r#"{"message":"slow","retry_after": 4.25,"global":false}"#), Some(4.25));
      assert_eq!(retry_after("{}"), None);
   }
}
