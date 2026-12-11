//! Finding the first reply to a message in pages of later messages.

/// A later message, as much of it as the search needs.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Later {
   pub id:       u64,
   pub author:   u64,
   /// The message it replies to.
   pub replies:  Option<u64>,
   pub mentions: Vec<u64>,
}

/// What counts as a reply.
#[derive(Clone, Copy, Default)]
pub struct Rules {
   /// Messages that mention the author count too.
   pub pings:  bool,
   /// Replies by the message's own author count too.
   pub author: bool,
}

/// The first reply to message `target` by `author` among `later`, oldest first.
#[must_use]
pub fn first_reply(later: &[Later], target: u64, author: u64, rules: Rules) -> Option<u64> {
   let mut sorted: Vec<&Later> = later.iter().filter(|each| each.id > target).collect();
   sorted.sort_by_key(|each| each.id);
   sorted
      .into_iter()
      .filter(|each| rules.author || each.author != author)
      .find(|each| each.replies == Some(target) || (rules.pings && each.mentions.contains(&author)))
      .map(|each| each.id)
}

/// The API path for up to 100 messages after `after`.
#[must_use]
pub fn page_path(channel: u64, after: u64) -> String {
   format!("/channels/{channel}/messages?after={after}&limit=100")
}

/// The id the next page starts after: the newest seen.
#[must_use]
pub fn next_after(page: &[Later]) -> Option<u64> {
   page.iter().map(|each| each.id).max()
}

#[cfg(test)]
mod tests {
   use super::*;

   fn later(id: u64, author: u64, replies: Option<u64>, mentions: &[u64]) -> Later {
      Later { id, author, replies, mentions: mentions.to_vec() }
   }

   #[test]
   fn finds_the_oldest_reply() {
      let page = [later(30, 2, Some(10), &[]), later(20, 3, Some(10), &[]), later(15, 4, None, &[])];
      assert_eq!(first_reply(&page, 10, 1, Rules::default()), Some(20));
   }

   #[test]
   fn skips_own_replies_unless_asked() {
      let page = [later(20, 1, Some(10), &[]), later(30, 2, Some(10), &[])];
      assert_eq!(first_reply(&page, 10, 1, Rules::default()), Some(30));
      assert_eq!(first_reply(&page, 10, 1, Rules { author: true, pings: false }), Some(20));
   }

   #[test]
   fn pings_count_when_asked() {
      let page = [later(20, 2, None, &[1]), later(30, 3, Some(10), &[])];
      assert_eq!(first_reply(&page, 10, 1, Rules::default()), Some(30));
      assert_eq!(first_reply(&page, 10, 1, Rules { pings: true, author: false }), Some(20));
   }

   #[test]
   fn nothing_found() {
      assert_eq!(first_reply(&[later(20, 2, Some(5), &[])], 10, 1, Rules::default()), None);
   }

   #[test]
   fn paging() {
      assert_eq!(page_path(7, 10), "/channels/7/messages?after=10&limit=100");
      assert_eq!(next_after(&[later(20, 1, None, &[]), later(40, 1, None, &[])]), Some(40));
      assert_eq!(next_after(&[]), None);
   }
}
