//! Reads times like "10m" or "5:30pm", and keeps the list of messages waiting to be sent.

/// One message waiting to be sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
   pub id:      u32,
   pub channel: u64,
   /// When to send it, in Unix milliseconds.
   pub at:      u64,
   pub text:    String,
   /// Failed sends so far.
   pub tries:   u8,
}

const SECOND: u64 = 1000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// The furthest ahead a message can be set, in days.
pub const MAX_DAYS: u64 = 365;

/// When `text` means, as Unix milliseconds, given the time now and the local offset in seconds.
///
/// Takes a length of time ("10m", "1h 30m", "2 hours", "45", read as minutes) or a clock time
/// ("17:30", "5pm", "5:30 am", "tomorrow 9:00"). A clock time already past today means tomorrow.
pub fn when(text: &str, now: u64, offset: i64) -> Result<u64, String> {
   let lower = text.trim().to_lowercase();
   let lower = lower.strip_prefix("in ").unwrap_or(&lower).trim();
   let lower = lower.strip_prefix("at ").unwrap_or(lower).trim();
   if lower.is_empty() {
      return Err("say when, such as 10m, 1h 30m or 5:30pm".to_owned());
   }
   let at = if let Some(length) = length(lower) {
      now.checked_add(length).ok_or("that is too far ahead")?
   } else if let Some(at) = clock(lower, now, offset) {
      at
   } else {
      return Err(format!("could not read \"{}\" as a time", text.trim()));
   };
   if at <= now {
      return Err("that time has already passed".to_owned());
   }
   if at - now > MAX_DAYS * DAY {
      return Err(format!("that is more than {MAX_DAYS} days ahead"));
   }
   Ok(at)
}

/// A length of time in milliseconds, such as "1h 30m" or "2 hours".
fn length(text: &str) -> Option<u64> {
   let mut total = 0u64;
   let mut rest = text.trim();
   let mut any = false;
   while !rest.is_empty() {
      let digits = rest.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(rest.len());
      if digits == 0 {
         return None;
      }
      let number: u64 = rest[..digits].parse().ok()?;
      rest = rest[digits..].trim_start();
      let word = rest.find(|ch: char| !ch.is_ascii_alphabetic()).unwrap_or(rest.len());
      let unit = match &rest[..word] {
         "" if !any => MINUTE,
         "s" | "sec" | "secs" | "second" | "seconds" => SECOND,
         "m" | "min" | "mins" | "minute" | "minutes" => MINUTE,
         "h" | "hr" | "hrs" | "hour" | "hours" => HOUR,
         "d" | "day" | "days" => DAY,
         "w" | "wk" | "week" | "weeks" => 7 * DAY,
         _ => return None,
      };
      total = total.checked_add(number.checked_mul(unit)?)?;
      rest = rest[word..].trim_start().trim_start_matches(',').trim_start();
      rest = rest.strip_prefix("and ").unwrap_or(rest).trim_start();
      any = true;
   }
   any.then_some(total)
}

/// A clock time today, or tomorrow when it has passed or the text starts with "tomorrow".
fn clock(text: &str, now: u64, offset: i64) -> Option<u64> {
   let (tomorrow, text) = match text.strip_prefix("tomorrow") {
      Some(rest) => (true, rest.trim().strip_prefix("at ").unwrap_or(rest.trim()).trim()),
      None => (false, text.strip_prefix("today").map_or(text, str::trim)),
   };
   let (text, half) = if let Some(rest) = text.strip_suffix("am") {
      (rest.trim(), Some(false))
   } else if let Some(rest) = text.strip_suffix("pm") {
      (rest.trim(), Some(true))
   } else {
      (text, None)
   };
   let (hour, minute) = match text.split_once(':') {
      Some((hour, minute)) => (hour.parse::<u64>().ok()?, minute.parse::<u64>().ok()?),
      None if half.is_some() => (text.parse::<u64>().ok()?, 0),
      None => return None,
   };
   let hour = match half {
      Some(_) if !(1..=12).contains(&hour) => return None,
      Some(false) => hour % 12,
      Some(true) => hour % 12 + 12,
      None => hour,
   };
   if hour > 23 || minute > 59 {
      return None;
   }
   let local = i128::from(now) + i128::from(offset) * 1000;
   let midnight = local - local.rem_euclid(i128::from(DAY));
   let mut at = midnight + i128::from(hour * HOUR + minute * MINUTE);
   if tomorrow || at <= local {
      at += i128::from(DAY);
   }
   u64::try_from(at - i128::from(offset) * 1000).ok()
}

/// Splits "10m hello" or "5:30 pm hello" into the time and the message, taking the longest
/// run of leading words that reads as a time.
pub fn split(text: &str, now: u64, offset: i64) -> Option<(u64, String)> {
   let words: Vec<&str> = text.split_whitespace().collect();
   for take in (1..=words.len().min(4)).rev() {
      if let Ok(at) = when(&words[..take].join(" "), now, offset) {
         let rest = text.trim_start();
         let mut cut = rest;
         for word in &words[..take] {
            cut = cut.trim_start().strip_prefix(word)?;
         }
         let message = cut.trim();
         return (!message.is_empty()).then(|| (at, message.to_owned()));
      }
   }
   None
}

/// How long until `at`, such as "in 1 hour 5 minutes".
#[must_use]
pub fn from_now(at: u64, now: u64) -> String {
   let minutes = at.saturating_sub(now).div_ceil(MINUTE);
   let (days, hours, minutes) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
   let mut parts = Vec::new();
   for (count, word) in [(days, "day"), (hours, "hour"), (minutes, "minute")] {
      match count {
         0 => {},
         1 => parts.push(format!("1 {word}")),
         n => parts.push(format!("{n} {word}s")),
      }
   }
   if parts.is_empty() { "in under a minute".to_owned() } else { format!("in {}", parts.join(" ")) }
}

/// The messages due at `now`, oldest first, at most `room` of them.
#[must_use]
pub fn due(items: &[Item], now: u64, room: usize) -> Vec<u32> {
   let mut ready: Vec<&Item> = items.iter().filter(|item| item.at <= now).collect();
   ready.sort_by_key(|item| (item.at, item.id));
   ready.into_iter().take(room).map(|item| item.id).collect()
}

/// The next free id.
#[must_use]
pub fn next_id(items: &[Item]) -> u32 {
   items.iter().map(|item| item.id).max().map_or(1, |id| id.saturating_add(1))
}

/// The list as JSON, for storage.
#[must_use]
pub fn encode(items: &[Item]) -> String {
   let rows: Vec<String> = items
      .iter()
      .map(|item| {
         format!(
            "{{\"id\":{},\"channel\":\"{}\",\"at\":{},\"text\":{},\"tries\":{}}}",
            item.id,
            item.channel,
            item.at,
            quote(&item.text),
            item.tries
         )
      })
      .collect();
   format!("[{}]", rows.join(","))
}

/// The body that sends `text`.
#[must_use]
pub fn body(text: &str, nonce: u64) -> String {
   format!("{{\"content\":{},\"nonce\":\"{nonce}\"}}", quote(text))
}

/// One line per waiting message, soonest first, for the list command.
#[must_use]
pub fn list(items: &[Item]) -> String {
   if items.is_empty() {
      return "No messages are waiting".to_owned();
   }
   let mut sorted: Vec<&Item> = items.iter().collect();
   sorted.sort_by_key(|item| (item.at, item.id));
   let lines: Vec<String> = sorted
      .iter()
      .map(|item| {
         let secs = item.at / 1000;
         let text = preview(&item.text);
         format!("`#{}` <t:{secs}:f> (<t:{secs}:R>) in <#{}>: {text}", item.id, item.channel)
      })
      .collect();
   lines.join("\n")
}

/// The first line of `text`, cut to 60 characters.
#[must_use]
pub fn preview(text: &str) -> String {
   let line = text.lines().next().unwrap_or_default();
   let mut out: String = line.chars().take(60).collect();
   if out.len() < text.len() {
      out.push('…');
   }
   out.replace('`', "'")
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

   /// 2026-01-01 10:00 UTC.
   const NOW: u64 = 1_767_261_600_000;

   #[test]
   fn reads_lengths() {
      assert_eq!(when("10m", NOW, 0), Ok(NOW + 10 * MINUTE));
      assert_eq!(when("in 1h 30m", NOW, 0), Ok(NOW + 90 * MINUTE));
      assert_eq!(when("2 hours and 5 minutes", NOW, 0), Ok(NOW + 125 * MINUTE));
      assert_eq!(when("45", NOW, 0), Ok(NOW + 45 * MINUTE));
      assert_eq!(when("90s", NOW, 0), Ok(NOW + 90 * SECOND));
      assert!(when("400d", NOW, 0).is_err());
      assert!(when("0m", NOW, 0).is_err());
      assert!(when("soon", NOW, 0).is_err());
   }

   #[test]
   fn reads_clock_times() {
      assert_eq!(when("17:30", NOW, 0), Ok(NOW + 7 * HOUR + 30 * MINUTE));
      assert_eq!(when("5:30pm", NOW, 0), Ok(NOW + 7 * HOUR + 30 * MINUTE));
      assert_eq!(when("at 5 pm", NOW, 0), Ok(NOW + 7 * HOUR));
      // Already past today, so tomorrow.
      assert_eq!(when("9am", NOW, 0), Ok(NOW + 23 * HOUR));
      assert_eq!(when("tomorrow 11:00", NOW, 0), Ok(NOW + 25 * HOUR));
      assert_eq!(when("12am", NOW, 0), Ok(NOW + 14 * HOUR));
      // Ten hours east of UTC it is 20:00, so 21:00 local is an hour away.
      assert_eq!(when("21:00", NOW, 10 * 3600), Ok(NOW + HOUR));
      assert!(when("25:00", NOW, 0).is_err());
      assert!(when("13pm", NOW, 0).is_err());
   }

   #[test]
   fn splits_time_from_message() {
      assert_eq!(split("10m hello there", NOW, 0), Some((NOW + 10 * MINUTE, "hello there".into())));
      assert_eq!(split("5:30 pm  hi", NOW, 0), Some((NOW + 7 * HOUR + 30 * MINUTE, "hi".into())));
      assert_eq!(split("10m", NOW, 0), None);
      assert_eq!(split("hello", NOW, 0), None);
   }

   #[test]
   fn says_how_long() {
      assert_eq!(from_now(NOW + 65 * MINUTE, NOW), "in 1 hour 5 minutes");
      assert_eq!(from_now(NOW + 2 * DAY + 30 * SECOND, NOW), "in 2 days 1 minute");
      assert_eq!(from_now(NOW, NOW), "in under a minute");
   }

   #[test]
   fn picks_due_messages_in_order() {
      let item = |id, at| Item { id, channel: 1, at, text: String::new(), tries: 0 };
      let items = [item(1, NOW + 5), item(2, NOW - 5), item(3, NOW - 9), item(4, NOW)];
      assert_eq!(due(&items, NOW, 10), vec![3, 2, 4]);
      assert_eq!(due(&items, NOW, 2), vec![3, 2]);
      assert_eq!(next_id(&items), 5);
      assert_eq!(next_id(&[]), 1);
   }

   #[test]
   fn encodes_and_lists() {
      let items = [Item { id: 2, channel: 9, at: 5000, text: "a \"b\"\nc".into(), tries: 1 }];
      assert_eq!(
         encode(&items),
         r#"[{"id":2,"channel":"9","at":5000,"text":"a \"b\"\nc","tries":1}]"#
      );
      assert_eq!(list(&items), "`#2` <t:5:f> (<t:5:R>) in <#9>: a \"b\"…");
      assert_eq!(list(&[]), "No messages are waiting");
      assert_eq!(body("hi", 3), r#"{"content":"hi","nonce":"3"}"#);
   }
}
