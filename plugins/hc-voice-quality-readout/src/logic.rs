//! Turning voice levels and ping into a short readout.

/// How much of the bar `db` dBFS fills, 0 (silence) to 1 (the loudest).
pub fn loudness(db: f32) -> f32 {
    if db.is_finite() {
        ((db.clamp(-100.0, 0.0) + 100.0) / 100.0).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A block bar for `db`, `width` blocks long.
pub fn bar(db: f32, width: usize) -> String {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "bounded to width")]
    let filled = ((loudness(db) * width as f32).round() as usize).min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

/// How a ping reads.
pub const fn ping_word(ms: u32) -> &'static str {
    if ms <= 60 {
        "good"
    } else if ms <= 150 {
        "ok"
    } else {
        "bad"
    }
}

/// The panel's second line, like `42 ms · good · 2 speaking`, with each part only when asked.
pub fn subtitle(ping: Option<u32>, speaking: usize, show_ping: bool, show_speaking: bool) -> String {
    let mut parts = Vec::new();
    if show_ping && let Some(ms) = ping {
        parts.push(format!("{ms} ms · {}", ping_word(ms)));
    }
    if show_speaking && speaking > 0 {
        parts.push(format!("{speaking} speaking"));
    }
    if parts.is_empty() { "In a call".to_owned() } else { parts.join(" · ") }
}

/// The loudest of the levels, or silence.
pub fn loudest(levels: &[f32]) -> f32 {
    levels.iter().copied().fold(-100.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loudness_is_a_share() {
        assert!((loudness(-100.0) - 0.0).abs() < f32::EPSILON);
        assert!((loudness(0.0) - 1.0).abs() < f32::EPSILON);
        assert!((loudness(-50.0) - 0.5).abs() < f32::EPSILON);
        assert!((loudness(-200.0) - 0.0).abs() < f32::EPSILON);
        assert!((loudness(f32::NAN) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_bar_fills_from_the_left() {
        assert_eq!(bar(0.0, 4), "████");
        assert_eq!(bar(-100.0, 4), "░░░░");
        assert_eq!(bar(-50.0, 4), "██░░");
        assert_eq!(bar(f32::NAN, 3), "░░░");
    }

    #[test]
    fn ping_words() {
        assert_eq!(ping_word(0), "good");
        assert_eq!(ping_word(60), "good");
        assert_eq!(ping_word(61), "ok");
        assert_eq!(ping_word(150), "ok");
        assert_eq!(ping_word(151), "bad");
    }

    #[test]
    fn the_subtitle_follows_the_settings() {
        assert_eq!(subtitle(Some(42), 2, true, true), "42 ms · good · 2 speaking");
        assert_eq!(subtitle(Some(42), 2, false, true), "2 speaking");
        assert_eq!(subtitle(Some(42), 0, true, true), "42 ms · good");
        assert_eq!(subtitle(None, 1, true, true), "1 speaking");
        assert_eq!(subtitle(None, 0, true, true), "In a call");
        assert_eq!(subtitle(Some(42), 0, false, false), "In a call");
    }

    #[test]
    fn the_loudest_wins() {
        assert_eq!(loudest(&[]), -100.0);
        assert!((loudest(&[-40.0, -12.5, -60.0]) + 12.5).abs() < f32::EPSILON);
    }
}
