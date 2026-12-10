//! Quick Theme Switcher: steps through your themes with keyboard shortcuts.
//!
//! Equicord's version listened for Ctrl+Shift+Arrows on the page and flipped Vencord's enabled
//! theme lists. Here each shortcut is a host shortcut, so Discord never sees the keys, and themes
//! are the `.theme.css` and `.theme.json` files in Sunbird's themes folder, plus any CSS links you
//! list. The list is read again on every press, so new files show up without a timer.

mod logic;

use std::cell::RefCell;

use exports::sunbird::plugin::ui_handler::Event;
use logic::{
   Order,
   Source,
   Theme,
};
use sunbird::plugin::{
   appearance::{
      Look,
      LookError,
      apply_theme,
      open_themes_folder,
      theme_css,
      themes,
   },
   commands::{
      Command,
      CommandShape,
      Invocation,
      Outcome,
      declare_command,
   },
   http::{
      Method,
      Request,
      fetch,
   },
   storage,
   types::Place,
   ui::{
      Choice,
      Mounted,
      Shortcut,
      add_shortcut,
      choose,
      toast,
   },
};

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Choice)]
enum Sort {
   #[choice(value = "alphabetical", label = "A to Z")]
   AToZ,
   #[choice(value = "reverse", label = "Z to A")]
   ZToA,
   #[choice(value = "listed", label = "Files first, then links, as listed")]
   Listed,
}

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "includeLocal",
      title = "Themes folder",
      description = "Step through the themes in Sunbird's themes folder",
      default = true
   )]
   local:   bool,
   #[setting(
      key = "includeOnline",
      title = "Theme links",
      description = "Step through the CSS links below as well",
      default = true
   )]
   online:  bool,
   #[setting(
      key = "themeLinks",
      title = "Theme links",
      description = "Links to CSS themes, one per line or split by commas. Each is downloaded \
                     when you switch to it",
      default = ""
   )]
   links:   String,
   #[setting(
      key = "sortOrder",
      title = "Order",
      description = "The order the shortcuts step through",
      default = Sort::AToZ
   )]
   sort:    Sort,
   #[setting(
      key = "showNotifications",
      title = "Toasts",
      description = "Say which theme is on, and when themes were added or removed",
      default = true
   )]
   toasts:  bool,
   #[setting(
      key = "nextKeys",
      title = "Next theme",
      description = "Shortcut, like ctrl+shift+right. Needs Ctrl or Alt; empty turns it off",
      default = "ctrl+shift+right"
   )]
   next:    String,
   #[setting(
      key = "previousKeys",
      title = "Previous theme",
      description = "Shortcut for the theme before",
      default = "ctrl+shift+left"
   )]
   prev:    String,
   #[setting(
      key = "enableKeys",
      title = "Theme on",
      description = "Shortcut that turns the current theme back on",
      default = "ctrl+shift+up"
   )]
   on:      String,
   #[setting(
      key = "disableKeys",
      title = "Theme off",
      description = "Shortcut that turns the theme off and brings Discord's look back",
      default = "ctrl+shift+down"
   )]
   off:     String,
   #[setting(
      key = "pickKeys",
      title = "Theme list",
      description = "Shortcut that opens a list of every theme to pick from",
      default = "ctrl+alt+t"
   )]
   pick:    String,
   #[setting(
      key = "reloadKeys",
      title = "Read the list again",
      description = "Shortcut that reads the themes folder and links again",
      default = "ctrl+shift+alt+r"
   )]
   reload:  String,
   #[setting(
      key = "commandName",
      title = "Command name",
      description = "What you type after the slash to open the theme list; empty for none",
      default = "theme"
   )]
   command: String,
}

const NEXT: u32 = 1;
const PREV: u32 = 2;
const ON: u32 = 3;
const OFF: u32 = 4;
const PICK: u32 = 5;
const RELOAD: u32 = 6;
const COMMAND: u32 = 7;

/// The theme id last switched to, kept so the plugin starts where it left off.
const CURRENT: &str = "current";

#[derive(Default)]
struct State {
   themes:    Vec<Theme>,
   at:        Option<usize>,
   look:      Option<Look>,
   shortcuts: Vec<Mounted>,
   command:   Option<Command>,
}

thread_local! {
   static STATE: RefCell<State> = RefCell::new(State::default());
}

fn look_error(err: &LookError) -> String {
   match err {
      LookError::NotOnThisPlatform => "themes need Sunbird on desktop".to_owned(),
      LookError::Failed(why) => why.clone(),
   }
}

/// The themes to step through, in the order set.
fn list(options: &Options) -> Vec<Theme> {
   let mut found = Vec::new();
   if options.local {
      match themes() {
         Ok(files) => found.extend(files.into_iter().map(|theme| Theme {
            id:     theme.file,
            name:   theme.name,
            source: Source::Local,
         })),
         Err(err) => log(&format!("no themes folder list: {}", look_error(&err))),
      }
   }
   if options.online {
      found.extend(logic::links(&options.links).into_iter().map(|link| Theme {
         name:   logic::link_name(&link),
         id:     link,
         source: Source::Online,
      }));
   }
   let order = match options.sort {
      Sort::AToZ => Order::AToZ,
      Sort::ZToA => Order::ZToA,
      Sort::Listed => Order::AsListed,
   };
   logic::sort(&mut found, order);
   found
}

fn log(text: &str) {
   sunbird::plugin::log::write(sunbird::plugin::log::Level::Info, text);
}

fn saved() -> Option<String> {
   storage::get(CURRENT).and_then(|json| {
      sunbird::plugin::json::Value::parse(&json).and_then(|value| value.text())
   })
}

/// Reads the list again and keeps the place of the theme last switched to.
fn refresh(quiet: bool) {
   let options = Options::load();
   let themes = list(&options);
   let before = STATE.with_borrow(|state| state.themes.len());
   let at = saved().and_then(|id| logic::find(&themes, &id));
   let had = STATE.with_borrow_mut(|state| {
      let had = !state.themes.is_empty();
      state.at = at.or(state.at.filter(|at| *at < themes.len()));
      state.themes = themes;
      had
   });
   let after = STATE.with_borrow(|state| state.themes.len());
   if !quiet
      && had
      && options.toasts
      && let Some(text) = logic::change(before, after)
   {
      toast(&text);
   }
}

/// The CSS at `link`.
async fn download(link: &str) -> Result<String, String> {
   let response = fetch(Request {
      method:  Method::Get,
      url:     link.to_owned(),
      headers: Vec::new(),
      body:    None,
   })
   .await
   .map_err(|err| format!("{err:?}"))?;
   if !(200..300).contains(&response.status) {
      return Err(format!("the link answered {}", response.status));
   }
   String::from_utf8(response.body).map_err(|_| "the link did not give text".to_owned())
}

/// Switches to the theme at `at` and says so.
async fn switch(at: usize) {
   let Some(theme) = STATE.with_borrow(|state| state.themes.get(at).cloned()) else {
      toast("No themes to switch to. Put .theme.css files in the themes folder");
      return;
   };
   let look = match theme.source {
      Source::Local => apply_theme(&theme.id).map_err(|err| look_error(&err)),
      Source::Online => match download(&theme.id).await {
         Ok(css) => theme_css(&css).map_err(|err| look_error(&err)),
         Err(err) => Err(err),
      },
   };
   match look {
      Ok(look) => {
         STATE.with_borrow_mut(|state| {
            state.look = Some(look);
            state.at = Some(at);
         });
         let json = format!("\"{}\"", theme.id.replace('\\', "\\\\").replace('"', "\\\""));
         if let Err(err) = storage::set(CURRENT, &json) {
            log(&format!("could not keep the current theme: {err:?}"));
         }
         if Options::load().toasts {
            toast(&format!("Theme: {}", theme.name));
         }
      },
      Err(err) => toast(&format!("Could not switch to {}: {err}", theme.name)),
   }
}

async fn step(back: bool) {
   refresh(false);
   let (at, len) = STATE.with_borrow(|state| (state.at, state.themes.len()));
   match logic::step(at, len, back) {
      Some(next) => switch(next).await,
      None => toast("No themes to switch to. Put .theme.css files in the themes folder"),
   }
}

fn off() {
   let had = STATE.with_borrow_mut(|state| state.look.take().is_some());
   if Options::load().toasts {
      toast(if had { "Theme off" } else { "No theme from Quick Theme Switcher is on" });
   }
}

/// A list of every theme to pick from.
async fn pick() {
   refresh(true);
   let rows: Vec<Choice> = STATE.with_borrow(|state| {
      state
         .themes
         .iter()
         .enumerate()
         .map(|(index, theme)| Choice {
            label:  if state.at == Some(index) {
               format!("{} (on now)", theme.name)
            } else {
               theme.name.clone()
            },
            icon:   None,
            danger: false,
         })
         .collect()
   });
   if rows.is_empty() {
      toast("No themes yet. Put .theme.css files in the themes folder");
      if let Err(err) = open_themes_folder() {
         log(&format!("could not open the themes folder: {}", look_error(&err)));
      }
      return;
   }
   if let Some(index) = choose(Some("Themes"), None, &rows).await {
      switch(usize::try_from(index).unwrap_or(usize::MAX)).await;
   }
}

/// Adds every shortcut set, and says which could not be added.
fn shortcuts() {
   let options = Options::load();
   STATE.with_borrow_mut(|state| state.shortcuts.clear());
   let wanted = [
      (NEXT, &options.next),
      (PREV, &options.prev),
      (ON, &options.on),
      (OFF, &options.off),
      (PICK, &options.pick),
      (RELOAD, &options.reload),
   ];
   let mut added = Vec::new();
   let mut failed = Vec::new();
   for (tag, text) in wanted {
      if text.trim().is_empty() {
         continue;
      }
      let Some(keys) = logic::keys(text) else {
         failed.push(format!("{text} (needs Ctrl or Alt and one key)"));
         continue;
      };
      let shortcut = Shortcut {
         key:   keys.key.clone(),
         ctrl:  keys.ctrl,
         shift: keys.shift,
         alt:   keys.alt,
      };
      match add_shortcut(tag, &shortcut) {
         Ok(mounted) => added.push(mounted),
         Err(err) => failed.push(format!("{} ({err:?})", logic::show(&keys))),
      }
   }
   STATE.with_borrow_mut(|state| state.shortcuts = added);
   if !failed.is_empty() {
      toast(&format!("Quick Theme Switcher could not add {}", failed.join(", ")));
   }
}

fn declare() -> Result<(), String> {
   STATE.with_borrow_mut(|state| state.command = None);
   let name = Options::load().command.trim().trim_start_matches('/').to_lowercase();
   if name.is_empty() {
      return Ok(());
   }
   let command = declare_command(
      COMMAND,
      &name,
      "Lists your themes to switch to",
      None,
      &CommandShape::Options(Vec::new()),
   )
   .map_err(|err| format!("/{name}: {err:?}"))?;
   STATE.with_borrow_mut(|state| state.command = Some(command));
   Ok(())
}

struct QuickThemeSwitcher;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [http],
   description: "Steps through your themes with keyboard shortcuts",
   version: "0.1.0",
   author: "DavidHiFi",
   // Its default keys are the composer's word-select keys, so it waits to be turned on.
   enabled: false,
)]
impl Plugin for QuickThemeSwitcher {
   async fn init() -> Result<(), String> {
      refresh(true);
      shortcuts();
      declare()
   }

   async fn setting_changed(key: OptionsKey, _settings: Options) {
      match key {
         OptionsKey::Local | OptionsKey::Online | OptionsKey::Links | OptionsKey::Sort => {
            refresh(true);
         },
         OptionsKey::Command => {
            if let Err(err) = declare() {
               toast(&format!("Quick Theme Switcher: {err}"));
            }
         },
         OptionsKey::Toasts => {},
         _ => shortcuts(),
      }
   }

   async fn invoked(_tag: u32, _invocation: Invocation, _place: Place) -> Outcome {
      pick().await;
      Outcome::None
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if !matches!(event, Event::Press) {
         return;
      }
      match tag {
         NEXT => step(false).await,
         PREV => step(true).await,
         ON => {
            refresh(true);
            let at = STATE.with_borrow(|state| state.at);
            switch(at.unwrap_or(0)).await;
         },
         OFF => off(),
         PICK => pick().await,
         RELOAD => {
            refresh(true);
            let count = STATE.with_borrow(|state| state.themes.len());
            toast(&format!("Read {count} theme{}", if count == 1 { "" } else { "s" }));
         },
         _ => {},
      }
   }
}
