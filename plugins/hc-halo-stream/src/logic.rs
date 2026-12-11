//! StreamEnhancer's plain logic: which request is Discord's stream preview upload and the picture
//! that goes in its place.

/// What a stream key names, for the log (the ids are left out).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamKind {
   /// `guild:{guild}:{channel}:{user}`
   Server,
   /// `call:{channel}:{user}`, a DM or group call.
   Call,
   /// A key of a shape Discord didn't use when this was written.
   Other,
}

/// The stream key of `path` when it is Discord's preview upload, `/streams/{key}/preview` (query
/// left out). The key's colons may come percent-encoded.
#[must_use]
pub fn preview_upload_key(path: &str) -> Option<String> {
   let path = path.split(['?', '#']).next().unwrap_or(path);
   let key = path.strip_prefix("/streams/")?.strip_suffix("/preview")?;
   if key.is_empty() || key.contains('/') {
      return None;
   }
   Some(key.replace("%3A", ":").replace("%3a", ":"))
}

/// Whether `method` and `path` are the preview upload, `POST /streams/{key}/preview`.
#[must_use]
pub fn is_preview_upload(method: &str, path: &str) -> bool {
   method.eq_ignore_ascii_case("POST") && preview_upload_key(path).is_some()
}

/// What `key` names.
#[must_use]
pub fn stream_kind(key: &str) -> StreamKind {
   let parts = key.split(':').collect::<Vec<_>>();
   let ids = |from: usize| {
      parts[from..]
         .iter()
         .all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
   };
   match parts.first() {
      Some(&"guild") if parts.len() == 4 && ids(1) => StreamKind::Server,
      Some(&"call") if parts.len() == 3 && ids(1) => StreamKind::Call,
      _ => StreamKind::Other,
   }
}

/// Whether `thumbnail` is the picture Discord's upload carries: a `data:image/...;base64,` URI.
#[must_use]
pub fn is_picture_uri(thumbnail: &str) -> bool {
   let Some(rest) = thumbnail.strip_prefix("data:image/") else {
      return false;
   };
   let Some((kind, data)) = rest.split_once(";base64,") else {
      return false;
   };
   !kind.is_empty()
      && kind.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.')
      && !data.is_empty()
      && data.bytes().all(is_base64)
}

const fn is_base64(byte: u8) -> bool {
   byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')
}

/// `uri` as a JSON string, when it is a picture URI. Its characters never need escaping.
#[must_use]
pub fn thumbnail_json(uri: &str) -> Option<String> {
   is_picture_uri(uri).then(|| format!("\"{uri}\""))
}

/// The native library's answer to `hc_stream_preview`: the picture's URI, or why there is none.
///
/// # Errors
///
/// When the library answered with an error or something that isn't a picture URI.
pub fn preview_answer(answer: &[u8]) -> Result<String, String> {
   let text = std::str::from_utf8(answer).map_err(|_| "the answer is not text".to_owned())?;
   if let Some(err) = text.strip_prefix("error: ") {
      return Err(err.to_owned());
   }
   if is_picture_uri(text) {
      Ok(text.to_owned())
   } else {
      Err("the answer is not a picture".to_owned())
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn the_preview_upload_matches() {
      assert_eq!(
         preview_upload_key("/streams/guild:1:2:3/preview").as_deref(),
         Some("guild:1:2:3")
      );
      assert_eq!(
         preview_upload_key("/streams/call%3A2%3A3/preview").as_deref(),
         Some("call:2:3")
      );
      assert_eq!(
         preview_upload_key("/streams/call:2:3/preview?x=1").as_deref(),
         Some("call:2:3")
      );
      assert!(is_preview_upload("POST", "/streams/guild:1:2:3/preview"));
      assert!(is_preview_upload("post", "/streams/guild:1:2:3/preview"));
   }

   #[test]
   fn other_requests_dont_match() {
      assert!(!is_preview_upload("GET", "/streams/guild:1:2:3/preview"));
      assert!(!is_preview_upload("POST", "/streams/guild:1:2:3/notify"));
      assert!(!is_preview_upload("POST", "/streams//preview"));
      assert!(!is_preview_upload("POST", "/streams/a/b/preview"));
      assert!(!is_preview_upload("POST", "/channels/1/messages"));
      assert!(!is_preview_upload("POST", "/users/@me/billing/subscriptions/preview"));
      assert!(!is_preview_upload("POST", "/streams?user_id=1&first=1"));
      assert!(!is_preview_upload("POST", "/quests/1/preview/complete"));
   }

   #[test]
   fn stream_keys_are_named() {
      assert_eq!(stream_kind("guild:1:2:3"), StreamKind::Server);
      assert_eq!(stream_kind("call:2:3"), StreamKind::Call);
      assert_eq!(stream_kind("guild:1:2"), StreamKind::Other);
      assert_eq!(stream_kind("call:x:3"), StreamKind::Other);
      assert_eq!(stream_kind("other"), StreamKind::Other);
   }

   #[test]
   fn picture_uris_are_recognised() {
      assert!(is_picture_uri("data:image/jpeg;base64,/9j/4AECAw=="));
      assert!(is_picture_uri("data:image/png;base64,iVBORw0KGgo="));
      assert!(!is_picture_uri("data:image/jpeg;base64,"));
      assert!(!is_picture_uri("data:text/plain;base64,aGk="));
      assert!(!is_picture_uri("https://example.com/a.jpg"));
      assert!(!is_picture_uri("data:image/jpeg;base64,ab\"cd"));
      assert!(!is_picture_uri("data:image/jpeg;base64,ab\\u0022"));
   }

   #[test]
   fn the_thumbnail_is_a_json_string() {
      assert_eq!(
         thumbnail_json("data:image/jpeg;base64,/9j/4A==").as_deref(),
         Some("\"data:image/jpeg;base64,/9j/4A==\"")
      );
      assert_eq!(thumbnail_json("data:image/jpeg;base64,a\"b"), None);
   }

   #[test]
   fn the_native_answer_is_read() {
      assert_eq!(
         preview_answer(b"data:image/jpeg;base64,/9j/4A=="),
         Ok("data:image/jpeg;base64,/9j/4A==".to_owned())
      );
      assert_eq!(
         preview_answer(b"error: could not read /x.jpg"),
         Err("could not read /x.jpg".to_owned())
      );
      assert!(preview_answer(b"something").is_err());
      assert!(preview_answer(&[0xFF, 0xFE]).is_err());
   }
}
