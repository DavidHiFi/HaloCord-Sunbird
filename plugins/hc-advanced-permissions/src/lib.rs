//! Advanced Permissions (Equicord's AdvancedPermissions): a channel's permissions page opens in
//! its advanced view instead of the simple one.
//!
//! It holds Sunbird's `advanced-permissions` switch while it runs. Discord remembers the view a
//! user picks with the page's toggle, and while nothing is remembered Sunbird makes the page start
//! advanced. A view the user picked with the toggle still wins. A Sunbird without that switch
//! answers `not-found-in-this-build`, and the plugin says it needs the newer Sunbird build instead
//! of failing. The switch is Windows only for now.

use std::cell::RefCell;

use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   tweaks::{
      Held,
      take,
   },
   ui::UiError,
};

/// Sunbird's switch name, spelled out so this builds against an SDK that does not list it yet.
const TWEAK: &str = "advanced-permissions";

thread_local! {
   static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

struct AdvancedPermissions;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [],
   enabled: false,
   description: "Advanced Permissions: a channel's permissions page opens in its advanced view",
   version: "0.1.0",
   author: "HaloCord (from Equicord's AdvancedPermissions)",
)]
impl Plugin for AdvancedPermissions {
   async fn init() -> Result<(), String> {
      match take(TWEAK) {
         Ok(held) => HELD.set(Some(held)),
         Err(err) => {
            let why = match err {
               UiError::NotFoundInThisBuild => "needs the newer Sunbird build".to_owned(),
               UiError::NotOnThisPlatform => "only works on Windows for now".to_owned(),
               _ => format!("Sunbird refused it ({})", err.name()),
            };
            write(
               Level::Warn,
               &format!("advanced-permissions: the page opens as before: {why}"),
            );
         },
      }
      Ok(())
   }
}
