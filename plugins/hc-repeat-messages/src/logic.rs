//! Builds the request body that sends a message again.

/// One file on the message being repeated.
pub struct File {
   pub name: String,
   pub url:  String,
}

/// What to send again.
pub struct Copy<'a> {
   pub content:  &'a str,
   pub stickers: &'a [u64],
   /// The message to reply to, as channel and message id.
   pub reply:    Option<(u64, u64)>,
   /// Whether the reply pings the person replied to.
   pub ping:     bool,
   /// Whether mentions in the text ping people again.
   pub mentions: bool,
   pub nonce:    u64,
}

/// The text to send: the content, then a list of the files, since a plugin cannot upload them.
#[must_use]
pub fn text(content: &str, files: &[File], list_files: bool) -> String {
   let mut out = content.trim_end().to_owned();
   if list_files && !files.is_empty() {
      if !out.is_empty() {
         out.push('\n');
      }
      out.push_str("Attachments:");
      for file in files {
         out.push_str(&format!("\n - {} ({})", file.name, file.url));
      }
   }
   out
}

/// Discord's limit on message length, in characters.
pub const LIMIT: usize = 2000;

/// The JSON body for `POST /channels/{id}/messages`.
#[must_use]
pub fn body(copy: &Copy) -> String {
   let mut out = format!("{{\"content\":{},\"nonce\":\"{}\"", quote(copy.content), copy.nonce);
   let parse = if copy.mentions { r#""users","roles","everyone""# } else { "" };
   out.push_str(&format!(
      ",\"allowed_mentions\":{{\"parse\":[{parse}],\"replied_user\":{}}}",
      copy.ping
   ));
   if let Some((channel, message)) = copy.reply {
      out.push_str(&format!(
         ",\"message_reference\":{{\"channel_id\":\"{channel}\",\"message_id\":\"{message}\",\
          \"fail_if_not_exists\":false}}"
      ));
   }
   if !copy.stickers.is_empty() {
      let ids: Vec<String> = copy.stickers.iter().map(|id| format!("\"{id}\"")).collect();
      out.push_str(&format!(",\"sticker_ids\":[{}]", ids.join(",")));
   }
   out.push('}');
   out
}

/// `text` as a JSON string.
#[must_use]
pub fn quote(text: &str) -> String {
   let mut out = String::with_capacity(text.len() + 2);
   out.push('"');
   for ch in text.chars() {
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
   out.push('"');
   out
}

#[cfg(test)]
mod tests {
   use super::*;

   fn file(name: &str) -> File {
      File { name: name.to_owned(), url: format!("https://cdn.example/{name}") }
   }

   #[test]
   fn lists_files_after_the_text() {
      let files = [file("a.png"), file("b.txt")];
      assert_eq!(
         text("hi ", &files, true),
         "hi\nAttachments:\n - a.png (https://cdn.example/a.png)\n - \
          b.txt (https://cdn.example/b.txt)"
      );
      let one = text("", &files[..1], true);
      assert_eq!(one, "Attachments:\n - a.png (https://cdn.example/a.png)");
      assert_eq!(text("hi", &files, false), "hi");
   }

   #[test]
   fn builds_a_plain_body() {
      let copy = Copy {
         content:  "say \"hi\"\n\\o/",
         stickers: &[],
         reply:    None,
         ping:     false,
         mentions: false,
         nonce:    7,
      };
      assert_eq!(
         body(&copy),
         concat!(
            r#"{"content":"say \"hi\"\n\\o/","nonce":"7","#,
            r#""allowed_mentions":{"parse":[],"replied_user":false}}"#
         )
      );
   }

   #[test]
   fn builds_a_reply_with_stickers() {
      let copy = Copy {
         content:  "x",
         stickers: &[11, 12],
         reply:    Some((100, 200)),
         ping:     true,
         mentions: true,
         nonce:    1,
      };
      let out = body(&copy);
      assert!(out.contains(r#""parse":["users","roles","everyone"],"replied_user":true"#));
      assert!(out.contains(r#""message_reference":{"channel_id":"100","message_id":"200""#));
      assert!(out.ends_with(r#""sticker_ids":["11","12"]}"#));
   }

   #[test]
   fn escapes_control_characters() {
      assert_eq!(quote("a\u{1}b"), "\"a\\u0001b\"");
   }
}
