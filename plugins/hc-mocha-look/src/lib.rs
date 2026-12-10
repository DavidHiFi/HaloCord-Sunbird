use std::cell::RefCell;

use hcs_logic::Palette;
use sunbird::plugin::{
   appearance::{
      Look,
      LookError,
      theme_css,
   },
   log::{
      Level,
      write,
   },
};

/// Every colour and the corner scale, each with MochaCord's value as default.
#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "bgTertiary",
      title = "Deepest background",
      description = "Server list and the darkest panels (hex, like #11111b)",
      default = "#11111b"
   )]
   bg_tertiary:  String,
   #[setting(
      key = "bgSecondary",
      title = "Side background",
      description = "Channel list and side panels",
      default = "#181825"
   )]
   bg_secondary: String,
   #[setting(
      key = "bgPrimary",
      title = "Main background",
      description = "The chat area",
      default = "#1e1e2e"
   )]
   bg_primary:   String,
   #[setting(
      key = "bgElevated",
      title = "Raised background",
      description = "Menus, popouts and cards",
      default = "#313244"
   )]
   bg_elevated:  String,
   #[setting(
      key = "accent",
      title = "Accent",
      description = "Buttons, links and selected items",
      default = "#89b4fa"
   )]
   accent:       String,
   #[setting(key = "text", title = "Text", description = "Normal text", default = "#cdd6f4")]
   text:         String,
   #[setting(
      key = "textMuted",
      title = "Muted text",
      description = "Timestamps, hints and quiet channels",
      default = "#7f849c"
   )]
   text_muted:   String,
   #[setting(
      key = "border",
      title = "Borders",
      description = "Lines between panels",
      default = "#45475a"
   )]
   border:       String,
   #[setting(
      key = "radius",
      title = "Corner roundness",
      description = "1 is Discord's own corners, 0 is square, up to 3",
      default = 1.25
   )]
   radius:       f64,
}

impl Options {
   fn palette(self) -> Palette {
      Palette {
         bg_tertiary:  self.bg_tertiary,
         bg_secondary: self.bg_secondary,
         bg_primary:   self.bg_primary,
         bg_elevated:  self.bg_elevated,
         accent:       self.accent,
         text:         self.text,
         text_muted:   self.text_muted,
         border:       self.border,
         radius_scale: self.radius,
      }
   }
}

thread_local! {
   static SHOWN: RefCell<Option<Look>> = const { RefCell::new(None) };
}

fn apply(options: Options) -> Result<(), String> {
   let css = hcs_logic::theme_css(&options.palette());
   // The old look goes first, so dropping it cannot take back the new one.
   SHOWN.set(None);
   match theme_css(&css) {
      Ok(look) => {
         SHOWN.set(Some(look));
         Ok(())
      },
      Err(LookError::Failed(why)) => {
         write(Level::Warn, &why);
         Err(why)
      },
      // Desktop Sunbird refuses this too when it cannot find the colour table
      // in the running Discord build.
      Err(LookError::NotOnThisPlatform) => {
         Err("Sunbird cannot recolour this Discord build yet".to_owned())
      },
   }
}

struct MochaLook;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [],
   description: "MochaCord's colours and rounder corners for Discord's native client, every colour adjustable",
   version: "0.1.0",
   author: "DavidHiFi",
)]
impl Plugin for MochaLook {
   async fn init() -> Result<(), String> {
      apply(Options::load())
   }

   async fn setting_changed(_key: OptionsKey, settings: Options) {
      let _ = apply(settings);
   }
}
