//! What HaloCord-Sunbird plugins compute, apart from the Sunbird calls, so
//! `cargo test` checks it on the host. Each plugin crate depends on this one.

pub mod json;
pub mod local;
pub mod time;
pub mod voice;

/// How a user is mentioned in a message.
#[must_use]
pub fn mention(user: u64) -> String {
   format!("<@{user}>")
}

/// Where a user's profile link points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkStyle {
   /// `https://discord.com/users/<id>`, opens in any browser or client.
   Web,
   /// `discord://-/users/<id>`, opens straight in the desktop client.
   App,
}

/// Wraps a link in `<` `>`, which Discord shows as a plain link with no preview card.
#[must_use]
pub fn no_preview(url: &str) -> String {
   format!("<{url}>")
}

#[must_use]
pub fn user_url(user: u64, style: LinkStyle) -> String {
   match style {
      LinkStyle::Web => format!("https://discord.com/users/{user}"),
      LinkStyle::App => format!("discord://-/users/{user}"),
   }
}

/// How several copied links are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separator {
   NewLine,
   Space,
}

impl Separator {
   const fn text(self) -> &'static str {
      match self {
         Self::NewLine => "\n",
         Self::Space => " ",
      }
   }
}

/// Joins links in order, dropping blanks and repeats.
#[must_use]
pub fn join_links<I, S>(links: I, separator: Separator) -> Option<String>
where
   I: IntoIterator<Item = S>,
   S: AsRef<str>,
{
   let mut kept: Vec<String> = Vec::new();
   for link in links {
      let link = link.as_ref().trim();
      if !link.is_empty() && !kept.iter().any(|seen| seen == link) {
         kept.push(link.to_owned());
      }
   }
   (!kept.is_empty()).then(|| kept.join(separator.text()))
}

/// A sticker's file kind, as Discord stores it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StickerFormat {
   Png,
   Apng,
   Lottie,
   Gif,
}

/// The link to a sticker's picture. `size` asks Discord's media server for
/// that many pixels across; Lottie stickers are animation files with no size.
#[must_use]
pub fn sticker_url(id: u64, format: StickerFormat, size: Option<u32>) -> String {
   let (host, ext) = match format {
      StickerFormat::Png | StickerFormat::Apng => ("media.discordapp.net", "png"),
      StickerFormat::Gif => ("media.discordapp.net", "gif"),
      StickerFormat::Lottie => ("discord.com", "json"),
   };
   let base = format!("https://{host}/stickers/{id}.{ext}");
   match (format, size) {
      (StickerFormat::Lottie, _) | (_, None) => base,
      (_, Some(size)) => format!("{base}?size={}", clamp_size(size)),
   }
}

/// Discord's media server serves powers of two from 16 to 4096.
#[must_use]
pub fn clamp_size(size: u32) -> u32 {
   size.clamp(16, 4096).next_power_of_two().min(4096)
}

/// What `insert-composer` types for a mention, with a space after it when asked.
#[must_use]
pub fn mention_insert(user: u64, trailing_space: bool) -> String {
   let mut text = mention(user);
   if trailing_space {
      text.push(' ');
   }
   text
}

/// The nine values a Sunbird desktop theme can set.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
   pub bg_tertiary:  String,
   pub bg_secondary: String,
   pub bg_primary:   String,
   pub bg_elevated:  String,
   pub accent:       String,
   pub text:         String,
   pub text_muted:   String,
   pub border:       String,
   pub radius_scale: f64,
}

/// MochaCord's colours: Catppuccin Mocha surfaces with MochaCord's blue accent.
pub const MOCHA: [(&str, &str); 8] = [
   ("bgTertiary", "#11111b"),
   ("bgSecondary", "#181825"),
   ("bgPrimary", "#1e1e2e"),
   ("bgElevated", "#313244"),
   ("accent", "#89b4fa"),
   ("text", "#cdd6f4"),
   ("textMuted", "#7f849c"),
   ("border", "#45475a"),
];

/// MochaCord's rounder corners, as a multiple of Discord's.
pub const MOCHA_RADIUS: f64 = 1.25;

/// `#rgb`, `#rrggbb` or `#rrggbbaa`, lower-cased, else `None`.
#[must_use]
pub fn hex_colour(text: &str) -> Option<String> {
   let text = text.trim();
   let digits = text.strip_prefix('#')?;
   let ok = matches!(digits.len(), 3 | 6 | 8) && digits.chars().all(|c| c.is_ascii_hexdigit());
   ok.then(|| format!("#{}", digits.to_ascii_lowercase()))
}

/// The radius scale Sunbird is given, kept between square and very round.
#[must_use]
pub fn radius(scale: f64) -> f64 {
   if scale.is_finite() { scale.clamp(0.0, 3.0) } else { 1.0 }
}

/// The CSS Sunbird's `theme-css` takes. A colour that is not a hex colour
/// falls back to its MochaCord default, so a typo never blanks the client.
#[must_use]
pub fn theme_css(palette: &Palette) -> String {
   let values = [
      ("bg-tertiary", &palette.bg_tertiary, MOCHA[0].1),
      ("bg-secondary", &palette.bg_secondary, MOCHA[1].1),
      ("bg-primary", &palette.bg_primary, MOCHA[2].1),
      ("bg-elevated", &palette.bg_elevated, MOCHA[3].1),
      ("accent-color", &palette.accent, MOCHA[4].1),
      ("text-normal", &palette.text, MOCHA[5].1),
      ("text-muted", &palette.text_muted, MOCHA[6].1),
      ("ui-border-color", &palette.border, MOCHA[7].1),
   ];
   let mut css = String::from(":root {");
   for (name, value, fallback) in values {
      let colour = hex_colour(value).unwrap_or_else(|| fallback.to_owned());
      css.push_str(&format!(" --{name}: {colour};"));
   }
   css.push_str(&format!(" --radius-scale: {}; }}", radius(palette.radius_scale)));
   css
}

#[cfg(test)]
mod tests {
   use super::*;

   fn mocha() -> Palette {
      Palette {
         bg_tertiary:  MOCHA[0].1.into(),
         bg_secondary: MOCHA[1].1.into(),
         bg_primary:   MOCHA[2].1.into(),
         bg_elevated:  MOCHA[3].1.into(),
         accent:       MOCHA[4].1.into(),
         text:         MOCHA[5].1.into(),
         text_muted:   MOCHA[6].1.into(),
         border:       MOCHA[7].1.into(),
         radius_scale: MOCHA_RADIUS,
      }
   }

   #[test]
   fn mentions_and_links() {
      assert_eq!(mention(80351110224678912), "<@80351110224678912>");
      assert_eq!(mention_insert(1, true), "<@1> ");
      assert_eq!(mention_insert(1, false), "<@1>");
      assert_eq!(user_url(42, LinkStyle::Web), "https://discord.com/users/42");
      assert_eq!(user_url(42, LinkStyle::App), "discord://-/users/42");
      assert_eq!(no_preview("https://discord.com/users/42"), "<https://discord.com/users/42>");
   }

   #[test]
   fn joins_links_without_blanks_or_repeats() {
      let links = ["https://a/1.png", " ", "https://a/2.mp4", "https://a/1.png"];
      assert_eq!(
         join_links(links, Separator::NewLine).as_deref(),
         Some("https://a/1.png\nhttps://a/2.mp4")
      );
      assert_eq!(
         join_links(links, Separator::Space).as_deref(),
         Some("https://a/1.png https://a/2.mp4")
      );
      assert_eq!(join_links(Vec::<String>::new(), Separator::Space), None);
   }

   #[test]
   fn sticker_links() {
      assert_eq!(
         sticker_url(7, StickerFormat::Png, Some(160)),
         "https://media.discordapp.net/stickers/7.png?size=256"
      );
      assert_eq!(
         sticker_url(7, StickerFormat::Apng, None),
         "https://media.discordapp.net/stickers/7.png"
      );
      assert_eq!(
         sticker_url(7, StickerFormat::Gif, Some(4096)),
         "https://media.discordapp.net/stickers/7.gif?size=4096"
      );
      assert_eq!(
         sticker_url(7, StickerFormat::Lottie, Some(512)),
         "https://discord.com/stickers/7.json"
      );
      assert_eq!(clamp_size(1), 16);
      assert_eq!(clamp_size(9000), 4096);
      assert_eq!(clamp_size(512), 512);
   }

   #[test]
   fn colours() {
      assert_eq!(hex_colour(" #ABCDEF ").as_deref(), Some("#abcdef"));
      assert_eq!(hex_colour("#fff").as_deref(), Some("#fff"));
      assert_eq!(hex_colour("#11223344").as_deref(), Some("#11223344"));
      assert_eq!(hex_colour("red"), None);
      assert_eq!(hex_colour("#12345"), None);
      assert_eq!(hex_colour("#gggggg"), None);
   }

   #[test]
   fn mocha_theme_css() {
      let css = theme_css(&mocha());
      assert_eq!(
         css,
         ":root { --bg-tertiary: #11111b; --bg-secondary: #181825; --bg-primary: #1e1e2e; \
          --bg-elevated: #313244; --accent-color: #89b4fa; --text-normal: #cdd6f4; \
          --text-muted: #7f849c; --ui-border-color: #45475a; --radius-scale: 1.25; }"
      );
   }

   #[test]
   fn bad_values_fall_back() {
      let mut palette = mocha();
      palette.accent = "not a colour".into();
      palette.radius_scale = f64::NAN;
      let css = theme_css(&palette);
      assert!(css.contains("--accent-color: #89b4fa;"));
      assert!(css.contains("--radius-scale: 1;"));
      palette.radius_scale = 99.0;
      assert!(theme_css(&palette).contains("--radius-scale: 3;"));
   }
}
