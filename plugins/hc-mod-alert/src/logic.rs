//! Works out whether someone is a server's owner, an admin or a moderator from role permissions.

use std::collections::HashMap;

pub const ADMINISTRATOR: u64 = 1 << 3;
/// Kick, ban, manage server and time out members.
pub const STRICT: u64 = (1 << 1) | (1 << 2) | (1 << 5) | (1 << 40);
/// `STRICT` plus manage channels, manage messages, mute, deafen and move members, and manage roles.
pub const BROAD: u64 = STRICT | (1 << 4) | (1 << 13) | (1 << 22) | (1 << 23) | (1 << 24) | (1 << 28);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
   Moderator,
   Admin,
   Owner,
}

impl Rank {
   #[must_use]
   pub const fn label(self) -> &'static str {
      match self {
         Self::Owner => "Server owner",
         Self::Admin => "Admin",
         Self::Moderator => "Moderator",
      }
   }
}

/// What a server's roles allow, by role id. The `@everyone` role's id is the server's.
#[derive(Default, Clone, Debug)]
pub struct Server {
   pub owner: Option<u64>,
   pub roles: HashMap<u64, u64>,
}

impl Server {
   /// The highest rank `user` holds with `member_roles`, given the permission bits that count as
   /// a moderator.
   #[must_use]
   pub fn rank(&self, guild: u64, user: u64, member_roles: &[u64], moderator: u64) -> Option<Rank> {
      if self.owner == Some(user) {
         return Some(Rank::Owner);
      }
      let everyone = self.roles.get(&guild).copied().unwrap_or(0);
      let bits = member_roles
         .iter()
         .filter_map(|role| self.roles.get(role))
         .fold(everyone, |bits, role| bits | role);
      if bits & ADMINISTRATOR != 0 {
         Some(Rank::Admin)
      } else if bits & moderator != 0 {
         Some(Rank::Moderator)
      } else {
         None
      }
   }
}

/// Whether the settings want a notice for `rank`.
#[must_use]
pub const fn wanted(rank: Rank, owner: bool, admin: bool, moderator: bool) -> bool {
   match rank {
      Rank::Owner => owner,
      Rank::Admin => admin,
      Rank::Moderator => moderator,
   }
}

/// A permission number Discord sends as text.
#[must_use]
pub fn bits(text: &str) -> u64 {
   text.trim().parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
   use super::*;

   fn server() -> Server {
      Server {
         owner: Some(1),
         roles: HashMap::from([(100, 0), (200, ADMINISTRATOR), (300, 1 << 13), (400, 1 << 40)]),
      }
   }

   #[test]
   fn ranks() {
      let server = server();
      assert_eq!(server.rank(100, 1, &[], STRICT), Some(Rank::Owner));
      assert_eq!(server.rank(100, 2, &[200], STRICT), Some(Rank::Admin));
      assert_eq!(server.rank(100, 3, &[400], STRICT), Some(Rank::Moderator));
      assert_eq!(server.rank(100, 4, &[300], STRICT), None);
      assert_eq!(server.rank(100, 4, &[300], BROAD), Some(Rank::Moderator));
      assert_eq!(server.rank(100, 5, &[999], BROAD), None);
   }

   #[test]
   fn everyone_role_counts() {
      let mut server = server();
      server.roles.insert(100, 1 << 2);
      assert_eq!(server.rank(100, 9, &[], STRICT), Some(Rank::Moderator));
   }

   #[test]
   fn settings_and_text() {
      assert!(wanted(Rank::Owner, true, false, false));
      assert!(!wanted(Rank::Moderator, true, true, false));
      assert_eq!(bits(" 1099511627776 "), 1 << 40);
      assert_eq!(bits("junk"), 0);
      assert_eq!(Rank::Admin.label(), "Admin");
      assert!(Rank::Owner > Rank::Admin);
   }
}
