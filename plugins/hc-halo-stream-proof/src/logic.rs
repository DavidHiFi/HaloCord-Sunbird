//! StreamProof's plain logic: which request is Discord's stream preview upload, and when a
//! dropped one is worth a log line.

/// Whether `method` and `path` are Discord's stream preview upload,
/// `POST /streams/{key}/preview` (query left out; the key's colons may come percent-encoded).
#[must_use]
pub fn is_preview_upload(method: &str, path: &str) -> bool {
   let path = path.split(['?', '#']).next().unwrap_or(path);
   method.eq_ignore_ascii_case("POST")
      && path
         .strip_prefix("/streams/")
         .and_then(|rest| rest.strip_suffix("/preview"))
         .is_some_and(|key| !key.is_empty() && !key.contains('/'))
}

/// Whether the `count`th drop (from 1) gets a log line: the first, then every tenth, so a client
/// that retries doesn't fill the log.
#[must_use]
pub const fn log_drop(count: u32) -> bool {
   count == 1 || count % 10 == 0
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn the_preview_upload_matches() {
      assert!(is_preview_upload("POST", "/streams/guild:1:2:3/preview"));
      assert!(is_preview_upload("POST", "/streams/call:2:3/preview"));
      assert!(is_preview_upload("POST", "/streams/call%3A2%3A3/preview?x=1"));
      assert!(is_preview_upload("post", "/streams/guild:1:2:3/preview"));
   }

   #[test]
   fn other_requests_pass() {
      assert!(!is_preview_upload("GET", "/streams/guild:1:2:3/preview"));
      assert!(!is_preview_upload("POST", "/streams/guild:1:2:3/notify"));
      assert!(!is_preview_upload("POST", "/streams//preview"));
      assert!(!is_preview_upload("POST", "/streams/a/b/preview"));
      assert!(!is_preview_upload("POST", "/users/@me/billing/subscriptions/preview"));
      assert!(!is_preview_upload("POST", "/quests/1/preview/complete"));
      assert!(!is_preview_upload("POST", "/channels/1/messages"));
   }

   #[test]
   fn drops_are_logged_sparingly() {
      let logged = (1..=30).filter(|&n| log_drop(n)).collect::<Vec<_>>();
      assert_eq!(logged, [1, 10, 20, 30]);
   }
}
