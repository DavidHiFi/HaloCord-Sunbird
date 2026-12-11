//! Search paths for someone's last message.

/// Where to look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
   /// One channel, in a server or not.
   Channel { guild: Option<u64>, channel: u64 },
   /// A whole server.
   Server(u64),
}

/// The search path for `author`'s newest message in `scope`.
#[must_use]
pub fn search_path(scope: Scope, author: u64) -> String {
   match scope {
      Scope::Channel { guild: Some(guild), channel } => {
         format!("/guilds/{guild}/messages/search?author_id={author}&channel_id={channel}&sort_by=timestamp&sort_order=desc")
      },
      Scope::Channel { guild: None, channel } => {
         format!("/channels/{channel}/messages/search?author_id={author}&sort_by=timestamp&sort_order=desc")
      },
      Scope::Server(guild) => format!("/guilds/{guild}/messages/search?author_id={author}&sort_by=timestamp&sort_order=desc"),
   }
}

/// The newest hit among `(channel, message)` pairs.
#[must_use]
pub fn newest(hits: &[(u64, u64)]) -> Option<(u64, u64)> {
   hits.iter().copied().max_by_key(|(_, message)| *message)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn paths() {
      assert_eq!(
         search_path(Scope::Channel { guild: Some(1), channel: 2 }, 3),
         "/guilds/1/messages/search?author_id=3&channel_id=2&sort_by=timestamp&sort_order=desc"
      );
      assert_eq!(search_path(Scope::Channel { guild: None, channel: 2 }, 3), "/channels/2/messages/search?author_id=3&sort_by=timestamp&sort_order=desc");
      assert_eq!(search_path(Scope::Server(1), 3), "/guilds/1/messages/search?author_id=3&sort_by=timestamp&sort_order=desc");
   }

   #[test]
   fn picks_newest() {
      assert_eq!(newest(&[(1, 10), (2, 30), (3, 20)]), Some((2, 30)));
      assert_eq!(newest(&[]), None);
   }
}
