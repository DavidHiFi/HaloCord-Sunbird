//! Spotting when most of your channel has moved somewhere else.

use std::collections::HashMap;

/// The channel most of `crew` moved to, when enough of them did. `crew` holds where each person
/// who shared your channel is now (none when they left voice); `mine` is your own channel.
#[must_use]
pub fn target(crew: &[Option<u64>], mine: u64, percent: u32, least: usize) -> Option<u64> {
   if crew.is_empty() {
      return None;
   }
   let mut counts: HashMap<u64, usize> = HashMap::new();
   for channel in crew.iter().flatten().filter(|channel| **channel != mine) {
      *counts.entry(*channel).or_default() += 1;
   }
   let (channel, count) = counts.into_iter().max_by_key(|(channel, count)| (*count, std::cmp::Reverse(*channel)))?;
   let percent = usize::try_from(percent.clamp(1, 100)).ok()?;
   (count >= least.max(1) && count * 100 >= percent * crew.len()).then_some(channel)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn follows_most() {
      assert_eq!(target(&[Some(2), Some(2), Some(1)], 1, 50, 2), Some(2));
      assert_eq!(target(&[Some(2), Some(1), Some(1)], 1, 50, 1), None);
   }

   #[test]
   fn leavers_count_against() {
      assert_eq!(target(&[Some(2), None, None, Some(2)], 1, 50, 2), Some(2));
      assert_eq!(target(&[Some(2), None, None], 1, 50, 1), None);
   }

   #[test]
   fn needs_enough_people() {
      assert_eq!(target(&[Some(2)], 1, 50, 2), None);
      assert_eq!(target(&[Some(2)], 1, 50, 1), Some(2));
      assert_eq!(target(&[], 1, 50, 1), None);
   }

   #[test]
   fn split_groups_stay() {
      assert_eq!(target(&[Some(2), Some(2), Some(3), Some(3)], 1, 60, 2), None);
   }
}
