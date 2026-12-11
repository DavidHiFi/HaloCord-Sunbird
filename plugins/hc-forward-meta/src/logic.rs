//! Builds the line under a forwarded message. No host calls, so it tests on the host.

/// Where a forwarded message came from, read from its `message_reference`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forward {
   pub guild:   Option<u64>,
   pub channel: u64,
   pub message: u64,
}

/// What to show, from the settings.
pub struct Shown<'a> {
   pub prefix:  &'a str,
   pub guild:   bool,
   pub channel: bool,
   pub time:    bool,
   pub style:   char,
   pub link:    bool,
}

/// Discord's epoch, in ms since 1970.
const EPOCH: u64 = 1_420_070_400_000;

/// When a message was sent, in seconds since 1970, from its id.
#[must_use]
pub fn sent(id: u64) -> u64 {
   ((id >> 22) + EPOCH) / 1000
}

/// Discord markup for the line, or `None` when every part is switched off.
#[must_use]
pub fn line(forward: Forward, guild_name: Option<&str>, shown: &Shown<'_>) -> Option<String> {
   let mut parts = Vec::new();
   if shown.channel {
      parts.push(format!("<#{}>", forward.channel));
   }
   if shown.guild {
      match (forward.guild, guild_name) {
         (Some(_), Some(name)) if !name.trim().is_empty() => parts.push(format!("in **{}**", escape(name.trim()))),
         (None, _) => parts.push("in a DM".to_owned()),
         _ => {},
      }
   }
   if shown.time {
      parts.push(format!("<t:{}:{}>", sent(forward.message), shown.style));
   }
   if shown.link {
      let place = forward.guild.map_or_else(|| "@me".to_owned(), |guild| guild.to_string());
      parts.push(format!(
         "[Jump](https://discord.com/channels/{place}/{}/{})",
         forward.channel, forward.message
      ));
   }
   if parts.is_empty() {
      return None;
   }
   let prefix = shown.prefix.trim();
   let body = parts.join(" · ");
   Some(if prefix.is_empty() { body } else { format!("{prefix} {body}") })
}

/// `#rgb`, `#rrggbb` or `#aarrggbb` as ARGB. Empty or bad text gives `None`, Discord's own colour.
#[must_use]
pub fn color(text: &str) -> Option<u32> {
   let hex = text.trim().trim_start_matches('#');
   let value = u32::from_str_radix(hex, 16).ok()?;
   match hex.len() {
      3 => {
         let (r, g, b) = ((value >> 8) & 0xF, (value >> 4) & 0xF, value & 0xF);
         Some(0xFF00_0000 | ((r * 0x11) << 16) | ((g * 0x11) << 8) | (b * 0x11))
      },
      6 => Some(0xFF00_0000 | value),
      8 => Some(value),
      _ => None,
   }
}

/// Keeps a server name from turning into markup.
fn escape(text: &str) -> String {
   let mut out = String::with_capacity(text.len());
   for ch in text.chars() {
      if matches!(ch, '\\' | '*' | '_' | '~' | '`' | '|' | '<' | '>' | '[' | ']' | '#' | '@' | ':') {
         out.push('\\');
      }
      out.push(ch);
   }
   out
}

#[cfg(test)]
mod tests {
   use super::*;

   const ALL: Shown<'static> =
      Shown { prefix: "Forwarded from", guild: true, channel: true, time: true, style: 'f', link: true };

   #[test]
   fn colors() {
      assert_eq!(color(""), None);
      assert_eq!(color("#abc"), Some(0xFFAA_BBCC));
      assert_eq!(color("949BA4"), Some(0xFF94_9BA4));
   }

   #[test]
   fn sent_time() {
      // 175928847299117063 is Discord's documented example: 2016-04-30 11:18:25.796 UTC.
      assert_eq!(sent(175_928_847_299_117_063), 1_462_015_105);
   }

   #[test]
   fn full_line() {
      let forward = Forward { guild: Some(1), channel: 2, message: 175_928_847_299_117_063 };
      assert_eq!(
         line(forward, Some("Cool *Server*"), &ALL).unwrap(),
         "Forwarded from <#2> · in **Cool \\*Server\\*** · <t:1462015105:f> · [Jump](https://discord.com/channels/1/2/175928847299117063)"
      );
   }

   #[test]
   fn dm_and_off() {
      let forward = Forward { guild: None, channel: 5, message: 175_928_847_299_117_063 };
      let shown = Shown { prefix: "", guild: true, channel: false, time: false, style: 'R', link: true };
      assert_eq!(line(forward, None, &shown).unwrap(), "in a DM · [Jump](https://discord.com/channels/@me/5/175928847299117063)");
      let none = Shown { prefix: "x", guild: false, channel: false, time: false, style: 'R', link: false };
      assert_eq!(line(forward, None, &none), None);
      // A server whose name is not cached yet leaves the server part out.
      let forward = Forward { guild: Some(1), ..forward };
      let only = Shown { prefix: "", guild: true, channel: false, time: false, style: 'R', link: false };
      assert_eq!(line(forward, None, &only), None);
   }
}
