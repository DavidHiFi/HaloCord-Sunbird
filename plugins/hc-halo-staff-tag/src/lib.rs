//! Staff Tag: Halo's StaffTag. In the server that is open, its owner, anyone holding Administrator
//! and anyone holding a permission to moderate or manage get a crown after their name on messages
//! and in the member list, in their role colour. Roles come from what Discord already keeps for
//! the server, so nothing is asked of Discord. Someone whose roles aren't known yet gets no mark.
mod logic;

use std::{
   cell::RefCell,
   collections::{
      HashMap,
      HashSet,
   },
};

use logic::{
   Kind,
   Role,
};
use sunbird::plugin::{
   gateway::{
      Filter,
      Payload,
      Subscription,
      subscribe,
   },
   host::{
      current_user,
      defer,
      sleep,
   },
   json::Value,
   log::{
      Level,
      write,
   },
   stores::{
      Cell,
      sql,
   },
   ui::{
      Decorator,
      Glyph,
      GlyphArt,
      Piece,
      Rendered,
      current_place,
      decorate,
   },
};
use sunbird_sdk::{
   Decoration,
   Event,
};

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "owners",
      title = "Mark owners",
      description = "The server's owner (on messages; the member list marks them already)",
      default = true
   )]
   owners:           bool,
   #[setting(
      key = "admins",
      title = "Mark admins",
      description = "Anyone holding Administrator",
      default = true
   )]
   admins:           bool,
   #[setting(
      key = "management",
      title = "Mark moderators",
      description = "Anyone who can manage the server, channels, roles, messages, threads or events, or kick, ban, mute, deafen or move people",
      default = true
   )]
   management:       bool,
   #[setting(
      key = "messages",
      title = "On messages",
      description = "After the author's name on messages",
      default = true
   )]
   messages:         bool,
   #[setting(
      key = "memberList",
      title = "In the member list",
      description = "After names in the member list",
      default = true
   )]
   member_list:      bool,
   #[setting(
      key = "useCrown",
      title = "Crown",
      description = "A crown; off shows the label as text",
      default = true
   )]
   crown:            bool,
   #[setting(
      key = "useRoleColor",
      title = "Role colour",
      description = "In the person's role colour; off uses gold, silver and bronze",
      default = true
   )]
   role_color:       bool,
   #[setting(
      key = "ownerLabel",
      title = "Owner label",
      description = "The text shown for owners without the crown",
      default = "Owner"
   )]
   owner_label:      String,
   #[setting(
      key = "adminLabel",
      title = "Admin label",
      description = "The text shown for admins without the crown",
      default = "Admin"
   )]
   admin_label:      String,
   #[setting(
      key = "managementLabel",
      title = "Moderator label",
      description = "The text shown for moderators without the crown",
      default = "Management"
   )]
   management_label: String,
   #[setting(
      key = "ignoreBots",
      title = "Skip bots",
      description = "No mark on bots",
      default = false
   )]
   ignore_bots:      bool,
   #[setting(
      key = "ignoreSelf",
      title = "Skip yourself",
      description = "No mark on you",
      default = false
   )]
   ignore_self:      bool,
}

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook {
   Created,
   Author,
   Member,
   Tick,
}

const CROWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M3 7l4.5 4L12 4l4.5 7L21 7l-2 11H5z"/></svg>"#;

#[derive(Default)]
struct State {
   guild:   Option<u64>,
   /// The open channel and its server, as last looked up in the cache.
   place:   Option<(u64, Option<u64>)>,
   owner:   Option<u64>,
   roles:   HashMap<u64, Role>,
   members: HashMap<u64, Vec<u64>>,
   bots:    HashSet<u64>,
   author:  Option<Decorator>,
   member:  Option<Decorator>,
   hooks:   Vec<Subscription>,
}

thread_local! {
   static STATE: RefCell<State> = RefCell::new(State::default());
}

fn snowflake(value: &Value) -> Option<u64> {
   value.text().and_then(|text| text.parse().ok()).or_else(|| value.unsigned())
}

fn ids(list: Option<Value>) -> Vec<u64> {
   list.map(|list| list.items()).unwrap_or_default().iter().filter_map(snowflake).collect()
}

fn redraw(state: &State, user: Option<u64>) {
   for decorator in [&state.author, &state.member].into_iter().flatten() {
      decorator.invalidate(user);
   }
}

/// The open server's owner, roles and the members Discord keeps, from its cache.
async fn load(guild: u64) -> (Option<u64>, HashMap<u64, Role>, HashMap<u64, Vec<u64>>, HashSet<u64>) {
   let mut owner = None;
   let mut roles = HashMap::new();
   let rows = sql("SELECT CAST(v AS TEXT) FROM guilds WHERE k = ?".to_owned(), vec![logic::guild_key(guild)])
      .await
      .map(|rows| rows.rows)
      .unwrap_or_default();
   if let Some(Cell::Text(text)) = rows.first().and_then(|row| row.first())
      && let Some(json) = Value::parse(text)
   {
      owner = json.get("properties").and_then(|properties| properties.get("owner_id")).as_ref().and_then(snowflake);
      for role in json.get("roles").map(|list| list.items()).unwrap_or_default() {
         let Some(id) = role.get("id").as_ref().and_then(snowflake) else { continue };
         let color = role
            .get("colors")
            .and_then(|colors| colors.get("primary_color"))
            .or_else(|| role.get("color"))
            .and_then(|color| color.unsigned())
            .and_then(|color| u32::try_from(color).ok())
            .unwrap_or(0);
         roles.insert(id, Role {
            permissions: role.get("permissions").as_ref().and_then(snowflake).unwrap_or(0),
            color,
            position: role.get("position").and_then(|position| position.integer()).unwrap_or(0),
         });
      }
   }
   // The member's id is the key's second half (`<guild:020>:<user:020>`), not a field of the row.
   let query = "SELECT ltrim(substr(k, 22), '0'), json_extract(CAST(v AS TEXT), '$.roles'), \
                json_extract(CAST(v AS TEXT), '$.user.bot') FROM members WHERE k LIKE ?";
   let rows = sql(query.to_owned(), vec![logic::members_pattern(guild)]).await.map(|rows| rows.rows).unwrap_or_default();
   let mut members = HashMap::new();
   let mut bots = HashSet::new();
   for row in rows {
      let user = match row.first() {
         Some(Cell::Text(text)) => text.parse().ok(),
         Some(Cell::Integer(number)) => u64::try_from(*number).ok(),
         _ => None,
      };
      let Some(user) = user else { continue };
      let member_roles = match row.get(1) {
         Some(Cell::Text(text)) => ids(Value::parse(text)),
         _ => Vec::new(),
      };
      if matches!(row.get(2), Some(Cell::Integer(1))) {
         bots.insert(user);
      }
      members.insert(user, member_roles);
   }
   (owner, roles, members, bots)
}

/// The server a channel belongs to, from the key Phoenix's cache files the channel under.
async fn guild_of(channel: u64) -> Option<u64> {
   let query = "SELECT k FROM channels WHERE k LIKE ? LIMIT 1".to_owned();
   let rows = sql(query, vec![logic::channel_pattern(channel)]).await.ok()?.rows;
   match rows.first()?.first()? {
      Cell::Text(key) => logic::guild_in_key(key),
      _ => None,
   }
}

/// The open server. Sunbird's desktop place names only the channel (its `guild` is always
/// empty there), so the server comes from the channel's cache key, looked up once per channel.
async fn open_guild() -> (Option<u64>, Option<u64>) {
   let place = current_place();
   let Some(channel) = place.channel else {
      return (None, place.guild);
   };
   if place.guild.is_some() {
      return (Some(channel), place.guild);
   }
   if let Some(guild) = STATE.with_borrow(|state| state.place.filter(|(known, _)| *known == channel).map(|(_, guild)| guild)) {
      return (Some(channel), guild);
   }
   let guild = guild_of(channel).await;
   STATE.with_borrow_mut(|state| state.place = Some((channel, guild)));
   (Some(channel), guild)
}

/// Follows the open server, loading its roles when it changes.
async fn follow() {
   let (channel, guild) = open_guild().await;
   if STATE.with_borrow(|state| state.guild) != guild {
      let loaded = match guild {
         Some(guild) => load(guild).await,
         None => Default::default(),
      };
      // Another chat may have opened while the cache answered; the next look loads that one.
      if current_place().channel == channel {
         if guild.is_some() {
            let staff = loaded
               .2
               .iter()
               .filter(|(user, roles)| logic::kind(**user, guild.unwrap_or(0), loaded.0, roles, &loaded.1).is_some())
               .count();
            write(
               Level::Info,
               &format!("hc-halo-staff-tag: open server has {} roles, {} known members, {staff} staff", loaded.1.len(), loaded.2.len()),
            );
         }
         STATE.with_borrow_mut(|state| {
            state.guild = guild;
            (state.owner, state.roles, state.members, state.bots) = loaded;
            redraw(state, None);
         });
      }
   }
}

struct StaffTag;

#[sunbird_sdk::plugin(
   platform: "desktop",
   tags: Hook,
   settings: Options,
   grants: [gateway],
   description: "Marks a server's owner, admins and moderators with a crown after their name on messages and in the member list",
   version: "0.1.0",
   author: "Halo",
)]
impl Plugin for StaffTag {
   async fn init() -> Result<(), String> {
      let created = subscribe(Hook::Created.into(), Event::MessageCreate.name(), Filter { channel: None, guild: None, author: None })
         .map_err(|err| format!("messages: {}", err.name()))?;
      let author = decorate(Hook::Author.into(), Decoration::AuthorName.name(), 0)
         .map_err(|err| format!("author-name: {}", err.name()))?;
      let member = decorate(Hook::Member.into(), Decoration::MemberName.name(), 0)
         .map_err(|err| format!("member-name: {}", err.name()))?;
      STATE.with_borrow_mut(|state| {
         state.hooks = vec![created];
         state.author = Some(author);
         state.member = Some(member);
      });
      follow().await;
      defer(Hook::Tick.into(), 0);
      Ok(())
   }

   async fn setting_changed(_key: OptionsKey, _settings: Options) {
      STATE.with_borrow(|state| redraw(state, None));
   }

   async fn deferred(tag: Hook, _id: u64) {
      if tag != Hook::Tick {
         return;
      }
      sleep(1000).await;
      follow().await;
      defer(Hook::Tick.into(), 0);
   }

   async fn gateway_event(_tag: Hook, payload: &Payload) {
      let json = payload.json();
      let (Some(guild), Some(author)) = (json.get("guild_id").as_ref().and_then(snowflake), payload.author()) else {
         return;
      };
      let Some(member) = json.get("member") else { return };
      let member_roles = ids(member.get("roles"));
      let bot = json.get("author").and_then(|author| author.get("bot")).and_then(|bot| bot.boolean()).unwrap_or(false);
      STATE.with_borrow_mut(|state| {
         if state.guild != Some(guild) || state.members.get(&author) == Some(&member_roles) {
            return;
         }
         state.members.insert(author, member_roles);
         if bot {
            state.bots.insert(author);
         }
         redraw(state, Some(author));
      });
   }

   fn render(tag: Hook, user: u64) -> Option<Rendered> {
      let options = Options::load();
      if (tag == Hook::Author && !options.messages) || (tag == Hook::Member && !options.member_list) {
         return None;
      }
      if options.ignore_self && current_user() == Some(user) {
         return None;
      }
      let (kind, role_color) = STATE.with_borrow(|state| {
         let guild = state.guild?;
         if options.ignore_bots && state.bots.contains(&user) {
            return None;
         }
         let known = state.members.get(&user);
         if known.is_none() && state.owner != Some(user) {
            return None;
         }
         let member_roles = known.map(Vec::as_slice).unwrap_or_default();
         let kind = logic::kind(user, guild, state.owner, member_roles, &state.roles)?;
         Some((kind, logic::role_color(member_roles, &state.roles)))
      })?;
      let (wanted, label) = match kind {
         // The member list crowns the owner itself.
         Kind::Owner => (options.owners && tag == Hook::Author, &options.owner_label),
         Kind::Admin => (options.admins, &options.admin_label),
         Kind::Management => (options.management, &options.management_label),
      };
      if !wanted {
         return None;
      }
      let color = if options.role_color { role_color.unwrap_or(kind.color()) } else { kind.color() };
      let icons = if options.crown {
         vec![Glyph { art: GlyphArt::Svg(CROWN.to_owned()), color: Some(color), uri: None }]
      } else {
         Vec::new()
      };
      Some(Rendered { pieces: vec![Piece { text: label.clone(), color: Some(color), icons }], tint: None })
   }
}
