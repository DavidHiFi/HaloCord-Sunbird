//! Who has a camera on in your call. Kept free of the SDK so it tests on the host.

use std::collections::HashMap;

/// Cameras last seen in the call you are in.
#[derive(Default)]
pub struct Cameras {
   call:  Option<u64>,
   state: HashMap<u64, bool>,
}

impl Cameras {
   /// You joined `call`, or left voice with none. Everything seen before is forgotten.
   pub fn join(&mut self, call: Option<u64>) {
      if self.call != call {
         self.call = call;
         self.state.clear();
      }
   }

   pub fn call(&self) -> Option<u64> {
      self.call
   }

   /// Someone's voice state: whether their camera just turned on (`Some(true)`) or off
   /// (`Some(false)`), or none when it did not change or they are not in your call. The first
   /// state seen for a person only sets what they have, as in the original.
   pub fn update(&mut self, user: u64, channel: Option<u64>, video: Option<bool>) -> Option<bool> {
      if self.call.is_none() || channel != self.call {
         self.state.remove(&user);
         return None;
      }
      let video = video?;
      let before = self.state.insert(user, video)?;
      (before != video).then_some(video)
   }
}

/// What the banner says.
pub fn text(name: &str, on: bool) -> String {
   let name = if name.trim().is_empty() { "Someone" } else { name.trim() };
   format!("{name} turned their camera {}", if on { "on" } else { "off" })
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn first_sight_only_learns() {
      let mut cams = Cameras::default();
      cams.join(Some(10));
      assert_eq!(cams.update(1, Some(10), Some(false)), None);
      assert_eq!(cams.update(1, Some(10), Some(true)), Some(true));
      assert_eq!(cams.update(1, Some(10), Some(true)), None);
      assert_eq!(cams.update(1, Some(10), Some(false)), Some(false));
   }

   #[test]
   fn other_calls_are_ignored() {
      let mut cams = Cameras::default();
      assert_eq!(cams.update(1, Some(10), Some(true)), None);
      cams.join(Some(10));
      assert_eq!(cams.update(1, Some(11), Some(true)), None);
      cams.update(1, Some(10), Some(false));
      assert_eq!(cams.update(1, None, Some(true)), None);
      assert_eq!(cams.update(1, Some(10), Some(true)), None);
   }

   #[test]
   fn moving_call_forgets() {
      let mut cams = Cameras::default();
      cams.join(Some(10));
      cams.update(1, Some(10), Some(false));
      cams.join(Some(20));
      assert_eq!(cams.call(), Some(20));
      assert_eq!(cams.update(1, Some(20), Some(true)), None);
   }

   #[test]
   fn banner_text() {
      assert_eq!(text("Ana", true), "Ana turned their camera on");
      assert_eq!(text(" ", false), "Someone turned their camera off");
   }
}
