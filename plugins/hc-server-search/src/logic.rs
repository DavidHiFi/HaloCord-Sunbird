//! Matching, ranking, channel access and landing for the search dialog. Only
//! std, so the tests run on the host.

/// Discord's VIEW_CHANNEL bit.
pub const VIEW_CHANNEL: u64 = 1 << 10;
/// Discord's ADMINISTRATOR bit.
pub const ADMINISTRATOR: u64 = 1 << 3;
/// Channel types the search offers: text, announcement, forum and media. Voice,
/// stage, categories and threads are left out.
pub const SEARCHED_TYPES: [i64; 4] = [0, 5, 15, 16];
/// Fewest and most results the dialog draws.
pub const FEWEST: usize = 1;
pub const MOST: usize = 200;

/// Which kinds of results a query asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
   All,
   Servers,
   Channels,
}

/// Splits Discord's quick switcher prefixes off a query: `*` for servers only,
/// `#` for channels only. The rest is trimmed and lower-cased.
#[must_use]
pub fn parse_query(query: &str) -> (Mode, String) {
   let query = query.trim_start();
   let (mode, rest) = match query.chars().next() {
      Some('*') => (Mode::Servers, &query[1..]),
      Some('#') => (Mode::Channels, &query[1..]),
      _ => (Mode::All, query),
   };
   (mode, rest.trim().to_lowercase())
}

/// How well `name` matches `needle` (already lower-case), best first: 0 exact,
/// 1 starts with it, 2 a word starts with it, 3 holds it anywhere. None when it
/// does not match.
#[must_use]
pub fn rank(name: &str, needle: &str) -> Option<u8> {
   let name = name.to_lowercase();
   if needle.is_empty() {
      return Some(3);
   }
   if name == needle {
      return Some(0);
   }
   if name.starts_with(needle) {
      return Some(1);
   }
   let mut word_start = false;
   for (at, _) in name.match_indices(needle) {
      let before = name[..at].chars().next_back();
      if before.is_none_or(|c| !c.is_alphanumeric()) {
         word_start = true;
         break;
      }
   }
   if word_start {
      return Some(2);
   }
   name.contains(needle).then_some(3)
}

/// A server or channel that matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
   pub guild:   u64,
   /// The channel, or none for a server.
   pub channel: Option<u64>,
   pub name:    String,
   /// The server's name, for a channel.
   pub server:  String,
   pub rank:    u8,
}

/// Sorts hits best match first, servers before channels on a tie, then by name,
/// and keeps at most `most`.
pub fn sort_hits(hits: &mut Vec<Hit>, most: usize) {
   hits.sort_by(|a, b| {
      a.rank
         .cmp(&b.rank)
         .then(a.channel.is_some().cmp(&b.channel.is_some()))
         .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
         .then_with(|| a.server.to_lowercase().cmp(&b.server.to_lowercase()))
         .then(a.channel.cmp(&b.channel))
   });
   hits.truncate(most);
}

/// The "Most results" setting as a count, kept between `FEWEST` and `MOST`.
#[must_use]
pub fn most(setting: f64) -> usize {
   if !setting.is_finite() {
      return 50;
   }
   (setting.round().max(FEWEST as f64) as usize).min(MOST)
}

/// A `LIKE` pattern holding `needle` anywhere, with `\` as the escape.
#[must_use]
pub fn like_pattern(needle: &str) -> String {
   let mut pattern = String::from("%");
   for c in needle.chars() {
      if matches!(c, '%' | '_' | '\\') {
         pattern.push('\\');
      }
      pattern.push(c);
   }
   pattern.push('%');
   pattern
}

/// The cache's key for an id: twenty digits, zero padded.
#[must_use]
pub fn key(id: u64) -> String {
   format!("{id:020}")
}

/// The cache's key for a member of a server.
#[must_use]
pub fn member_key(guild: u64, user: u64) -> String {
   format!("{}:{}", key(guild), key(user))
}

/// Reads a permission number Discord sends as a decimal string.
#[must_use]
pub fn bits(text: &str) -> u64 {
   text.trim().parse().unwrap_or(0)
}

/// One permission overwrite on a channel. `member` is true for a person, false
/// for a role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overwrite {
   pub id:     u64,
   pub member: bool,
   pub allow:  u64,
   pub deny:   u64,
}

/// What the dialog knows about the user in one server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Access {
   /// The server's base permissions for the user: @everyone plus every role
   /// they hold.
   pub base:  u64,
   pub owner: bool,
   /// Role ids the user holds, without @everyone.
   pub roles: Vec<u64>,
   /// False when the user's own member entry was missing, so nothing gets
   /// hidden.
   pub known: bool,
}

/// Base permissions from @everyone's bits and the user's role bits, the way
/// Discord adds them.
#[must_use]
pub fn base(everyone: u64, roles: &[u64]) -> u64 {
   roles.iter().fold(everyone, |all, role| all | role)
}

/// True when `access` lets the user see a channel with these overwrites.
/// `guild` is also the @everyone role's id.
#[must_use]
pub fn can_view(access: &Access, guild: u64, me: u64, overwrites: &[Overwrite]) -> bool {
   if !access.known || access.owner || access.base & ADMINISTRATOR != 0 {
      return true;
   }
   let mut perms = access.base;
   if let Some(everyone) = overwrites.iter().find(|o| !o.member && o.id == guild) {
      perms = (perms & !everyone.deny) | everyone.allow;
   }
   let (mut allow, mut deny) = (0, 0);
   for o in overwrites
      .iter()
      .filter(|o| !o.member && o.id != guild && access.roles.contains(&o.id))
   {
      allow |= o.allow;
      deny |= o.deny;
   }
   perms = (perms & !deny) | allow;
   if let Some(mine) = overwrites.iter().find(|o| o.member && o.id == me) {
      perms = (perms & !mine.deny) | mine.allow;
   }
   perms & VIEW_CHANNEL != 0
}

/// Where pressing a server goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
   /// The channel last open there, which Discord picks itself. Picked here, it
   /// falls back to the first.
   Last,
   /// The first channel in the list the user can see.
   First,
   /// The server's system messages channel, else the first.
   System,
   /// The server's rules channel, else the first.
   Rules,
}

/// A channel the landing can pick, with where it sits in the channel list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
   pub id:              u64,
   pub position:        i64,
   /// The category's position, or none for a channel outside any category.
   pub parent_position: Option<i64>,
   pub visible:         bool,
}

/// The channel a server press lands on, from the channels the user can see, or
/// none when there is none. Channels outside a category come first, as in
/// Discord's list.
#[must_use]
pub fn landing(
   spots: &[Spot],
   landing: Landing,
   system: Option<u64>,
   rules: Option<u64>,
) -> Option<u64> {
   let wanted = match landing {
      Landing::Last | Landing::First => None,
      Landing::System => system,
      Landing::Rules => rules,
   };
   if let Some(wanted) = wanted
      && spots.iter().any(|s| s.id == wanted && s.visible)
   {
      return Some(wanted);
   }
   spots
      .iter()
      .filter(|s| s.visible)
      .min_by_key(|s| {
         (
            s.parent_position.is_some(),
            s.parent_position.unwrap_or(0),
            s.position,
            s.id,
         )
      })
      .map(|s| s.id)
}

/// The text a result button shows.
#[must_use]
pub fn label(hit: &Hit) -> String {
   match hit.channel {
      Some(_) => format!("#{}  ({})", hit.name, hit.server),
      None => hit.name.clone(),
   }
}

/// The keys of a shortcut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
   pub key:   String,
   pub ctrl:  bool,
   pub shift: bool,
   pub alt:   bool,
}

/// `text` like `Ctrl+Shift+F` as keys, or none when it is empty, has more than
/// one plain key, or has no Ctrl or Alt, which Sunbird needs for a shortcut.
#[must_use]
pub fn shortcut(text: &str) -> Option<Keys> {
   let mut keys = Keys {
      key:   String::new(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   for part in text
      .split('+')
      .map(str::trim)
      .filter(|part| !part.is_empty())
   {
      match part.to_ascii_lowercase().as_str() {
         "ctrl" | "control" | "cmd" | "command" => keys.ctrl = true,
         "shift" => keys.shift = true,
         "alt" | "option" => keys.alt = true,
         _ if keys.key.is_empty() => keys.key = part.to_ascii_uppercase(),
         _ => return None,
      }
   }
   (!keys.key.is_empty() && (keys.ctrl || keys.alt)).then_some(keys)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn shortcut_reads() {
      let keys = shortcut("ctrl + shift + f").expect("keys");
      assert_eq!(
         (keys.key.as_str(), keys.ctrl, keys.shift, keys.alt),
         ("F", true, true, false)
      );
      assert_eq!(shortcut("shift+f"), None);
      assert_eq!(shortcut("ctrl+f+g"), None);
      assert_eq!(shortcut(""), None);
   }

   fn hit(name: &str, channel: Option<u64>, rank: u8) -> Hit {
      Hit {
         guild: 1,
         channel,
         name: name.to_owned(),
         server: "S".to_owned(),
         rank,
      }
   }

   #[test]
   fn prefixes_pick_the_mode() {
      assert_eq!(
         parse_query("  *Gaming "),
         (Mode::Servers, "gaming".to_owned())
      );
      assert_eq!(
         parse_query("#General"),
         (Mode::Channels, "general".to_owned())
      );
      assert_eq!(parse_query("halo"), (Mode::All, "halo".to_owned()));
      assert_eq!(parse_query(""), (Mode::All, String::new()));
      assert_eq!(parse_query("#"), (Mode::Channels, String::new()));
   }

   #[test]
   fn ranks_exact_then_prefix_then_word_then_inside() {
      assert_eq!(rank("General", "general"), Some(0));
      assert_eq!(rank("general-chat", "gen"), Some(1));
      assert_eq!(rank("off-topic", "topic"), Some(2));
      assert_eq!(rank("Halo Fans", "fans"), Some(2));
      assert_eq!(rank("screenshots", "shot"), Some(3));
      assert_eq!(rank("music", "zzz"), None);
      assert_eq!(rank("anything", ""), Some(3));
   }

   #[test]
   fn word_start_finds_a_later_match() {
      assert_eq!(rank("catcat cat", "cat"), Some(1));
      assert_eq!(rank("xcat cat", "cat"), Some(2));
   }

   #[test]
   fn sorts_by_rank_then_servers_then_name_and_caps() {
      let mut hits = vec![
         hit("b", Some(5), 1),
         hit("a", Some(6), 1),
         hit("z", None, 1),
         hit("x", None, 0),
      ];
      sort_hits(&mut hits, 3);
      let names: Vec<&str> = hits.iter().map(|h| h.name.as_str()).collect();
      assert_eq!(names, ["x", "z", "a"]);
   }

   #[test]
   fn most_is_clamped() {
      assert_eq!(most(50.0), 50);
      assert_eq!(most(0.0), 1);
      assert_eq!(most(-4.0), 1);
      assert_eq!(most(5000.0), 200);
      assert_eq!(most(f64::NAN), 50);
      assert_eq!(most(7.6), 8);
   }

   #[test]
   fn like_pattern_escapes_wildcards() {
      assert_eq!(like_pattern("a_b%c\\"), "%a\\_b\\%c\\\\%");
      assert_eq!(like_pattern(""), "%%");
   }

   #[test]
   fn keys_are_padded() {
      assert_eq!(key(42), "00000000000000000042");
      assert_eq!(
         member_key(1, 2),
         "00000000000000000001:00000000000000000002"
      );
   }

   #[test]
   fn bits_read_strings() {
      assert_eq!(bits("1024"), 1024);
      assert_eq!(bits(" 8 "), 8);
      assert_eq!(bits("nope"), 0);
   }

   fn access(base: u64, roles: Vec<u64>) -> Access {
      Access {
         base,
         owner: false,
         roles,
         known: true,
      }
   }

   const GUILD: u64 = 100;
   const ME: u64 = 7;

   #[test]
   fn base_adds_roles() {
      assert_eq!(base(VIEW_CHANNEL, &[1, 2]), VIEW_CHANNEL | 3);
   }

   #[test]
   fn sees_a_plain_channel_with_view() {
      assert!(can_view(&access(VIEW_CHANNEL, vec![]), GUILD, ME, &[]));
      assert!(!can_view(&access(0, vec![]), GUILD, ME, &[]));
   }

   #[test]
   fn everyone_deny_hides_and_role_allow_shows() {
      let deny_all = Overwrite {
         id:     GUILD,
         member: false,
         allow:  0,
         deny:   VIEW_CHANNEL,
      };
      let role_allow = Overwrite {
         id:     55,
         member: false,
         allow:  VIEW_CHANNEL,
         deny:   0,
      };
      assert!(!can_view(&access(VIEW_CHANNEL, vec![]), GUILD, ME, &[
         deny_all
      ]));
      assert!(can_view(&access(VIEW_CHANNEL, vec![55]), GUILD, ME, &[
         deny_all, role_allow
      ]));
      assert!(!can_view(&access(VIEW_CHANNEL, vec![56]), GUILD, ME, &[
         deny_all, role_allow
      ]));
   }

   #[test]
   fn role_allow_beats_role_deny_and_member_beats_roles() {
      let a = Overwrite {
         id:     1,
         member: false,
         allow:  VIEW_CHANNEL,
         deny:   0,
      };
      let b = Overwrite {
         id:     2,
         member: false,
         allow:  0,
         deny:   VIEW_CHANNEL,
      };
      assert!(can_view(&access(0, vec![1, 2]), GUILD, ME, &[a, b]));
      let me_deny = Overwrite {
         id:     ME,
         member: true,
         allow:  0,
         deny:   VIEW_CHANNEL,
      };
      assert!(!can_view(&access(0, vec![1]), GUILD, ME, &[a, me_deny]));
      let me_allow = Overwrite {
         id:     ME,
         member: true,
         allow:  VIEW_CHANNEL,
         deny:   0,
      };
      assert!(can_view(&access(0, vec![2]), GUILD, ME, &[b, me_allow]));
   }

   #[test]
   fn owner_admin_and_unknown_see_everything() {
      let deny_all = Overwrite {
         id:     GUILD,
         member: false,
         allow:  0,
         deny:   VIEW_CHANNEL,
      };
      let mut owner = access(0, vec![]);
      owner.owner = true;
      assert!(can_view(&owner, GUILD, ME, &[deny_all]));
      assert!(can_view(&access(ADMINISTRATOR, vec![]), GUILD, ME, &[
         deny_all
      ]));
      assert!(can_view(&Access::default(), GUILD, ME, &[deny_all]));
   }

   fn spot(id: u64, position: i64, parent_position: Option<i64>, visible: bool) -> Spot {
      Spot {
         id,
         position,
         parent_position,
         visible,
      }
   }

   #[test]
   fn landing_prefers_loose_channels_then_category_order() {
      let spots = [
         spot(1, 0, Some(1), true),
         spot(2, 5, None, true),
         spot(3, 0, Some(0), true),
      ];
      assert_eq!(landing(&spots, Landing::First, None, None), Some(2));
      let spots = [
         spot(1, 0, Some(1), true),
         spot(3, 2, Some(0), true),
         spot(4, 1, Some(0), true),
      ];
      assert_eq!(landing(&spots, Landing::First, None, None), Some(4));
   }

   #[test]
   fn landing_skips_hidden_and_falls_back() {
      let spots = [
         spot(1, 0, None, false),
         spot(2, 1, None, true),
         spot(9, 3, None, true),
      ];
      assert_eq!(landing(&spots, Landing::First, None, None), Some(2));
      assert_eq!(landing(&spots, Landing::System, Some(9), None), Some(9));
      assert_eq!(landing(&spots, Landing::Rules, Some(9), Some(1)), Some(2));
      assert_eq!(landing(&spots, Landing::Rules, None, None), Some(2));
      assert_eq!(
         landing(&[spot(1, 0, None, false)], Landing::First, None, None),
         None
      );
   }

   #[test]
   fn labels_show_the_server_for_channels() {
      assert_eq!(label(&hit("general", Some(3), 0)), "#general  (S)");
      assert_eq!(label(&hit("Halo", None, 0)), "Halo");
   }
}
