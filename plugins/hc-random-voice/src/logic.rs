//! Picking a random voice channel.

/// A voice channel and how many people sit in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
   pub guild:   u64,
   pub channel: u64,
   pub people:  usize,
}

/// Which rooms count.
#[derive(Clone, Default)]
pub struct Rules {
   /// Only these servers; empty means every server.
   pub servers: Vec<u64>,
   pub min:     usize,
   /// 0 means no upper limit.
   pub max:     usize,
   /// The channel you are in now, which is skipped.
   pub current: Option<u64>,
}

/// Server IDs from the setting: any run of digits, split by anything else.
#[must_use]
pub fn server_list(text: &str) -> Vec<u64> {
   text.split(|c: char| !c.is_ascii_digit()).filter_map(|part| part.parse().ok()).filter(|id| *id > 0).collect()
}

/// Whether `room` fits the rules.
#[must_use]
pub fn fits(room: &Room, rules: &Rules) -> bool {
   (rules.servers.is_empty() || rules.servers.contains(&room.guild))
      && room.people >= rules.min
      && (rules.max == 0 || room.people <= rules.max)
      && rules.current != Some(room.channel)
}

/// One room that fits, chosen by `seed`, or none when none fits.
#[must_use]
pub fn pick(rooms: &[Room], rules: &Rules, seed: u64) -> Option<Room> {
   let mut fitting: Vec<Room> = rooms.iter().copied().filter(|room| fits(room, rules)).collect();
   fitting.sort_by_key(|room| room.channel);
   let count = u64::try_from(fitting.len()).ok().filter(|count| *count > 0)?;
   let index = usize::try_from(mix(seed) % count).ok()?;
   fitting.get(index).copied()
}

/// Spreads a clock reading so nearby seeds land far apart.
fn mix(seed: u64) -> u64 {
   let mut value = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
   value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
   value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
   value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
   use super::*;

   fn room(guild: u64, channel: u64, people: usize) -> Room {
      Room { guild, channel, people }
   }

   #[test]
   fn reads_server_lists() {
      assert_eq!(server_list("12, 34\n56"), vec![12, 34, 56]);
      assert_eq!(server_list(""), Vec::<u64>::new());
      assert_eq!(server_list("0 x 7"), vec![7]);
   }

   #[test]
   fn filters_by_rules() {
      let rules = Rules { servers: vec![1], min: 2, max: 5, current: Some(11) };
      assert!(fits(&room(1, 10, 3), &rules));
      assert!(!fits(&room(2, 20, 3), &rules));
      assert!(!fits(&room(1, 10, 1), &rules));
      assert!(!fits(&room(1, 10, 6), &rules));
      assert!(!fits(&room(1, 11, 3), &rules));
      assert!(fits(&room(9, 90, 60), &Rules { min: 1, ..Rules::default() }));
   }

   #[test]
   fn picks_only_fitting_rooms() {
      let rooms = [room(1, 10, 0), room(1, 11, 2), room(1, 12, 4)];
      let rules = Rules { min: 1, ..Rules::default() };
      for seed in 0..50 {
         let chosen = pick(&rooms, &rules, seed).unwrap();
         assert!(chosen.channel == 11 || chosen.channel == 12);
      }
      assert_eq!(pick(&rooms, &Rules { min: 9, ..Rules::default() }, 3), None);
   }

   #[test]
   fn spreads_over_rooms() {
      let rooms = [room(1, 10, 1), room(1, 11, 1), room(1, 12, 1)];
      let rules = Rules { min: 1, ..Rules::default() };
      let mut seen = [false; 3];
      for seed in 0..30 {
         let chosen = pick(&rooms, &rules, seed * 1000).unwrap();
         seen[(chosen.channel - 10) as usize] = true;
      }
      assert_eq!(seen, [true; 3]);
   }
}
