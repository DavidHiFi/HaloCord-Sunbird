//! Meter math for Voice VU Meters: how full a bar is, how it falls, how long a peak holds, and
//! the small picture drawn beside a name. Kept to std so it runs under plain `rustc --test`.

/// How much of the bar is left after 20 ms with no louder sound, as Kurtcord's meter fell.
pub const FALL: f32 = 0.86;
/// How long a peak mark stays put before it falls back with the bar.
pub const PEAK_HOLD_MS: u64 = 1500;
/// The quietest and loudest floors the setting may pick.
pub const FLOOR_RANGE: (f64, f64) = (-90.0, -10.0);
/// Steps a bar is cut into when deciding whether it needs drawing again.
pub const BUCKETS: f32 = 24.0;

/// Where a sound sits on a bar that starts at `floor` dB and ends at 0 dB, from 0 to 1.
#[must_use]
pub fn fraction(db: f32, floor: f32) -> f32 {
   if !db.is_finite() || floor >= 0.0 {
      return 0.0;
   }
   ((db - floor) / -floor).clamp(0.0, 1.0)
}

/// The floor setting, kept inside the range the meter can draw.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "clamped to a small range first")]
pub fn floor(setting: f64) -> f32 {
   let (low, high) = FLOOR_RANGE;
   if setting.is_finite() { setting.clamp(low, high) as f32 } else { -60.0 }
}

/// One person's bar: where it is now, its peak and when that peak was set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meter {
   pub level:   f32,
   pub peak:    f32,
   pub peak_db: f32,
   peak_at:     u64,
   seen:        u64,
}

impl Meter {
   /// Moves the bar to a new reading of `db`, `now` in milliseconds. A louder sound jumps the bar
   /// up at once; a quieter one lets it fall at `FALL` per 20 ms. With `hold`, the peak waits
   /// `PEAK_HOLD_MS` before it falls too.
   pub fn step(&mut self, db: f32, floor: f32, now: u64, hold: bool) {
      let target = fraction(db, floor);
      let elapsed = if self.seen == 0 { 0 } else { now.saturating_sub(self.seen) };
      self.seen = now;
      #[expect(clippy::cast_precision_loss, reason = "a gap between frames is small")]
      let decay = FALL.powf(elapsed as f32 / 20.0);
      self.level = target.max(self.level * decay);
      if self.level >= self.peak {
         self.peak = self.level;
         self.peak_db = if db.is_finite() { db.max(floor) } else { floor };
         self.peak_at = now;
      } else if !hold || now.saturating_sub(self.peak_at) > PEAK_HOLD_MS {
         self.peak = self.level.max(self.peak * decay);
         if self.peak <= self.level {
            self.peak_db = db.max(floor);
         }
      }
   }

   /// Clears the peak so it starts again from the bar.
   pub const fn reset_peak(&mut self) {
      self.peak = self.level;
      self.peak_db = -100.0;
      self.peak_at = 0;
   }

   /// A coarse step for the bar and its peak, so a name is drawn again only when it would look
   /// different.
   #[must_use]
   #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "0 to 24")]
   pub fn bucket(&self, numbers: bool) -> (u8, u8, i16) {
      let peak_db = if numbers { self.peak_db.round() as i16 } else { 0 };
      ((self.level * BUCKETS) as u8, (self.peak * BUCKETS) as u8, peak_db)
   }
}

/// Which people get a peak number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
   All,
   Me,
   Others,
}

/// Which sound gets a peak number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
   Voice,
   Streams,
   Both,
}

/// Whether a peak number shows for this person's voice or stream.
#[must_use]
pub const fn shows_number(who: Who, surface: Surface, mine: bool, stream: bool) -> bool {
   let person = match who {
      Who::All => true,
      Who::Me => mine,
      Who::Others => !mine,
   };
   let sound = match surface {
      Surface::Both => true,
      Surface::Voice => !stream,
      Surface::Streams => stream,
   };
   person && sound
}

/// The frame rate setting, as the rate Sunbird can give (it tops out at 30).
#[must_use]
pub fn fps(setting: u32) -> u32 {
   setting.clamp(1, 30)
}

/// A peak as text, like `-12 dB`.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "rounded dB")]
pub fn db_text(db: f32) -> String {
   if !db.is_finite() || db <= -99.0 {
      return "quiet".to_owned();
   }
   format!("{} dB", db.round() as i32)
}

/// Green up to 70%, orange to 90%, red above, like the original meter.
#[must_use]
pub fn color(at: f32) -> u32 {
   if at >= 0.9 {
      0xFFF2_3F43
   } else if at >= 0.7 {
      0xFFF0_B232
   } else {
      0xFF23_A55A
   }
}

/// The bar beside a name, drawn in one colour as Discord fills a mark: a faint track, the filled
/// part, and a thin line at the peak. `width` is in tenths of the glyph height, so 30 is three
/// times as wide as tall.
#[must_use]
pub fn svg(level: f32, peak: Option<f32>, width: u32) -> String {
   let width = width.clamp(10, 60);
   let fill = level.clamp(0.0, 1.0);
   #[expect(clippy::cast_precision_loss, reason = "small")]
   let span = width as f32;
   let mut art = format!(
      r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} 10"><rect x="0" y="3" width="{width}" height="4" rx="2" fill="black" fill-opacity="0.25"/><rect x="0" y="3" width="{filled:.1}" height="4" rx="2" fill="black"/>"#,
      filled = fill * span,
   );
   if let Some(peak) = peak.filter(|peak| *peak > 0.02) {
      let x = (peak.clamp(0.0, 1.0) * span).clamp(0.5, span - 0.5);
      art.push_str(&format!(
         r#"<rect x="{left:.1}" y="1" width="1" height="8" fill="black"/>"#,
         left = x - 0.5,
      ));
   }
   art.push_str("</svg>");
   art
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn fraction_maps_floor_to_zero_and_zero_to_one() {
      assert!((fraction(-60.0, -60.0)).abs() < f32::EPSILON);
      assert!((fraction(0.0, -60.0) - 1.0).abs() < f32::EPSILON);
      assert!((fraction(-30.0, -60.0) - 0.5).abs() < 1e-6);
      assert!((fraction(-100.0, -60.0)).abs() < f32::EPSILON);
      assert!((fraction(f32::NAN, -60.0)).abs() < f32::EPSILON);
   }

   #[test]
   fn floor_stays_in_range() {
      assert!((floor(-200.0) + 90.0).abs() < f32::EPSILON);
      assert!((floor(0.0) + 10.0).abs() < f32::EPSILON);
      assert!((floor(f64::NAN) + 60.0).abs() < f32::EPSILON);
   }

   #[test]
   fn bar_jumps_up_and_falls_slowly() {
      let mut meter = Meter::default();
      meter.step(0.0, -60.0, 1000, true);
      assert!((meter.level - 1.0).abs() < f32::EPSILON);
      meter.step(-100.0, -60.0, 1020, true);
      assert!((meter.level - FALL).abs() < 1e-5);
      meter.step(-100.0, -60.0, 1060, true);
      assert!((meter.level - FALL.powi(3)).abs() < 1e-5);
   }

   #[test]
   fn peak_holds_then_falls() {
      let mut meter = Meter::default();
      meter.step(-6.0, -60.0, 1000, true);
      let top = meter.peak;
      meter.step(-100.0, -60.0, 2000, true);
      assert!((meter.peak - top).abs() < f32::EPSILON, "held for 1.5 s");
      meter.step(-100.0, -60.0, 2600, true);
      assert!(meter.peak < top, "falls after the hold");
   }

   #[test]
   fn peak_without_hold_falls_at_once() {
      let mut meter = Meter::default();
      meter.step(-6.0, -60.0, 1000, false);
      let top = meter.peak;
      meter.step(-100.0, -60.0, 1100, false);
      assert!(meter.peak < top);
   }

   #[test]
   fn reset_peak_drops_to_bar() {
      let mut meter = Meter::default();
      meter.step(-6.0, -60.0, 1000, true);
      meter.step(-100.0, -60.0, 1100, true);
      meter.reset_peak();
      assert!((meter.peak - meter.level).abs() < f32::EPSILON);
      assert_eq!(db_text(meter.peak_db), "quiet");
   }

   #[test]
   fn buckets_only_change_on_visible_steps() {
      let mut a = Meter::default();
      a.step(-31.0, -60.0, 1000, true);
      let mut b = Meter::default();
      b.step(-31.1, -60.0, 1000, true);
      assert_eq!(a.bucket(false), b.bucket(false));
   }

   #[test]
   fn peak_number_rules() {
      assert!(shows_number(Who::All, Surface::Both, false, true));
      assert!(!shows_number(Who::Me, Surface::Both, false, false));
      assert!(!shows_number(Who::Others, Surface::Both, true, false));
      assert!(!shows_number(Who::All, Surface::Voice, false, true));
      assert!(shows_number(Who::All, Surface::Streams, false, true));
   }

   #[test]
   fn fps_tops_out_at_30() {
      assert_eq!(fps(60), 30);
      assert_eq!(fps(15), 15);
      assert_eq!(fps(0), 1);
   }

   #[test]
   fn colors_follow_loudness() {
      assert_eq!(color(0.2), 0xFF23_A55A);
      assert_eq!(color(0.8), 0xFFF0_B232);
      assert_eq!(color(0.95), 0xFFF2_3F43);
   }

   #[test]
   fn svg_draws_bar_and_peak() {
      let art = svg(0.5, Some(0.8), 30);
      assert!(art.starts_with("<svg"));
      assert!(art.contains(r#"width="15.0""#));
      assert!(art.contains(r#"y="1""#));
      assert!(!svg(0.5, None, 30).contains(r#"y="1""#));
   }

   #[test]
   fn db_text_rounds() {
      assert_eq!(db_text(-12.4), "-12 dB");
      assert_eq!(db_text(-100.0), "quiet");
   }
}
