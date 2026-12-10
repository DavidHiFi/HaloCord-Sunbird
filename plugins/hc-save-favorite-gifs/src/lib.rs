//! Save Favorite GIFs: copies every favourite GIF link, or only the ones that still load.
//!
//! Equicord's version saved the links to a text file from its toolbox. Plugins here cannot write
//! files, so this copies the list to the clipboard instead, from a page that `/savegifs` or the
//! GIF picker's right-click menu opens. It reads the list from Discord itself, or from this
//! computer's cache when that fails, and can check every GIF in parallel to drop dead links.

mod logic;

use std::{
   cell::RefCell,
   future::Future,
   pin::Pin,
   task::Poll,
};

use exports::sunbird::plugin::ui_handler::Event;
use logic::Gif;
use sunbird::plugin::{
   commands::{
      Command,
      CommandShape,
      Invocation,
      Outcome,
      declare_command,
   },
   discord::get,
   http::{
      Method,
      Request,
      fetch,
   },
   json::Value,
   stores::{
      Cell,
      sql,
   },
   types::Place,
   ui::{
      Align,
      Button,
      ButtonStyle,
      Choice,
      Component,
      GifAction,
      Mounted,
      Node,
      PickedGif,
      Scroll,
      Space,
      Stack,
      Text,
      TextStyle,
      add_gif_action,
      copy,
      open_page,
      open_url,
      toast,
   },
};

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Choice)]
enum Links {
   #[choice(value = "page", label = "The link you send, like a Tenor page")]
   Page,
   #[choice(value = "media", label = "The picture file itself")]
   Media,
}

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "commandName",
      title = "Command name",
      description = "What you type after the slash to open the list",
      default = "savegifs"
   )]
   name:    String,
   #[setting(
      key = "fresh",
      title = "Ask Discord for the list",
      description = "Read the newest list from Discord. Off reads this computer's cache only",
      default = true
   )]
   fresh:   bool,
   #[setting(
      key = "links",
      title = "Links to copy",
      description = "Which link each GIF is copied as",
      default = Links::Page
   )]
   links:   Links,
   #[setting(
      key = "newestFirst",
      title = "Newest first",
      description = "Put the GIFs you saved last at the top. Off puts the oldest first",
      default = true
   )]
   newest:  bool,
   #[setting(
      key = "checkAtOnce",
      title = "Checks at once",
      description = "How many GIFs the working check loads at the same time",
      default = 8.0
   )]
   at_once: f64,
   #[setting(
      key = "gifMenu",
      title = "GIF picker menu rows",
      description = "Add Favourite GIFs and Copy GIF link to a GIF's right-click menu",
      default = true
   )]
   menu:    bool,
   #[setting(
      key = "shown",
      title = "Rows on the page",
      description = "How many GIFs the page lists. The copy buttons always take every one",
      default = 100.0
   )]
   shown:   f64,
}

const COMMAND: u32 = 1;
const PAGE: u32 = 2;
const STATIC: u32 = 3;
const COPY_ALL: u32 = 4;
const COPY_WORKING: u32 = 5;
const COPY_BROKEN: u32 = 6;
const RELOAD: u32 = 7;
const GIF_LIST: u32 = 8;
const GIF_COPY: u32 = 9;
/// Two buttons per listed GIF from here: copy, then open.
const ROWS: u32 = 1000;

const FRECENCY: &str = "SELECT hex(v) FROM user_settings_proto WHERE k = 'settings.frecency'";

#[derive(Default)]
struct State {
   command:  Option<Command>,
   menu:     Vec<GifAction>,
   page:     Option<Mounted>,
   gifs:     Vec<Gif>,
   from:     &'static str,
   checking: bool,
}

thread_local! {
   static STATE: RefCell<State> = RefCell::new(State::default());
}

fn cell_text(cell: Option<&Cell>) -> Option<String> {
   match cell {
      Some(Cell::Text(text)) => Some(text.clone()),
      Some(Cell::Blob(bytes)) => String::from_utf8(bytes.clone()).ok(),
      _ => None,
   }
}

/// The list from Discord's settings endpoint, which only reads.
async fn from_discord() -> Option<Vec<Gif>> {
   let response = get("/users/@me/settings-proto/2").await.ok()?;
   if !(200..300).contains(&response.status) {
      return None;
   }
   let settings = Value::parse(&response.body)?.get("settings")?.text()?;
   logic::favorites(&logic::base64(&settings)?)
}

/// The list from this computer's cache.
async fn from_cache() -> Option<Vec<Gif>> {
   let rows = sql(FRECENCY.to_owned(), Vec::new()).await.ok()?.rows;
   let hex = cell_text(rows.first()?.first())?;
   logic::favorites(&logic::unhex(&hex)?)
}

/// Reads the favourites, sorted as set, and keeps them for the page and the copy buttons.
async fn read() -> Result<usize, String> {
   let options = Options::load();
   let mut found = None;
   if options.fresh {
      found = from_discord().await.map(|gifs| (gifs, "Read from Discord just now."));
   }
   if found.is_none() {
      found = from_cache().await.map(|gifs| (gifs, "Read from this computer's cache."));
   }
   let (mut gifs, from) = found.ok_or("no favourite GIF list found")?;
   logic::sort(&mut gifs, options.newest);
   let count = gifs.len();
   STATE.with_borrow_mut(|state| {
      state.gifs = gifs;
      state.from = from;
   });
   Ok(count)
}

/// Runs every future at once and gives back their answers in order.
async fn all<F: Future>(futures: Vec<F>) -> Vec<F::Output> {
   let mut futures: Vec<Pin<Box<F>>> = futures.into_iter().map(Box::pin).collect();
   let mut out: Vec<Option<F::Output>> = futures.iter().map(|_| None).collect();
   std::future::poll_fn(|cx| {
      let mut done = true;
      for (slot, future) in out.iter_mut().zip(&mut futures) {
         if slot.is_none() {
            match future.as_mut().poll(cx) {
               Poll::Ready(value) => *slot = Some(value),
               Poll::Pending => done = false,
            }
         }
      }
      if done { Poll::Ready(()) } else { Poll::Pending }
   })
   .await;
   out.into_iter().flatten().collect()
}

/// Whether the picture at `url` still loads: a HEAD first, then a GET for hosts that refuse HEAD.
async fn loads(url: String) -> bool {
   let request = |method| Request {
      method,
      url: url.clone(),
      headers: Vec::new(),
      body: None,
   };
   match fetch(request(Method::Head)).await {
      Ok(response) if logic::working(response.status) => true,
      Ok(response) if response.status != 405 && response.status != 501 => false,
      _ => fetch(request(Method::Get)).await.is_ok_and(|response| logic::working(response.status)),
   }
}

/// Checks every GIF and copies the ones that load, or the ones that do not when `broken`.
async fn check(broken: bool) {
   if STATE.with_borrow(|state| state.checking) {
      toast("Save Favorite GIFs: a check is already running");
      return;
   }
   let gifs = STATE.with_borrow(|state| state.gifs.clone());
   if gifs.is_empty() {
      toast("No favourite GIFs found");
      return;
   }
   let options = Options::load();
   #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped")]
   let at_once = options.at_once.clamp(1.0, 32.0) as usize;
   STATE.with_borrow_mut(|state| state.checking = true);
   toast(&format!("Checking {} GIFs. This can take a minute", gifs.len()));
   let mut good = Vec::with_capacity(gifs.len());
   for batch in gifs.chunks(at_once) {
      let answers = all(batch.iter().map(|gif| loads(gif.check_url().to_owned())).collect()).await;
      good.extend(answers);
   }
   STATE.with_borrow_mut(|state| state.checking = false);
   let media = options.links == Links::Media;
   let chosen: Vec<&Gif> =
      gifs.iter().zip(&good).filter(|(_, ok)| **ok != broken).map(|(gif, _)| gif).collect();
   let working = good.iter().filter(|ok| **ok).count();
   let dead = gifs.len() - working;
   if chosen.is_empty() {
      toast(&format!("{working} GIFs load and {dead} do not. Nothing copied"));
      return;
   }
   copy(&logic::export(chosen.iter().copied(), media));
   let what = if broken { dead } else { working };
   let kind = if broken { "broken" } else { "working" };
   toast(&format!("Copied {what} {kind} links. {working} load, {dead} do not"));
}

fn copy_all() {
   let media = Options::load().links == Links::Media;
   let (text, count) =
      STATE.with_borrow(|state| (logic::export(&state.gifs, media), state.gifs.len()));
   if count == 0 {
      toast("No favourite GIFs found");
   } else {
      copy(&text);
      toast(&format!("Copied {count} GIF links"));
   }
}

fn node(tag: u32, component: &Component) -> Result<Node, String> {
   Node::create(tag, component).map_err(|err| format!("{err:?}"))
}

fn stack(gap: Space, align: Align) -> Stack {
   Stack {
      gap,
      align,
      wrap: false,
   }
}

fn label(value: String, style: TextStyle) -> Result<Node, String> {
   node(STATIC, &Component::Text(Text {
      value,
      style,
      color: None,
   }))
}

fn button(tag: u32, text: &str) -> Result<Node, String> {
   node(tag, &Component::Button(Button {
      label:    text.to_owned(),
      icon:     None,
      style:    ButtonStyle::Secondary,
      active:   false,
      disabled: false,
   }))
}

/// Opens the page with every favourite and the copy buttons.
fn show() -> Result<(), String> {
   let options = Options::load();
   #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped")]
   let shown = options.shown.clamp(0.0, 1000.0) as usize;
   let media = options.links == Links::Media;
   let (gifs, from) = STATE.with_borrow(|state| (state.gifs.clone(), state.from));
   let root = node(PAGE, &Component::Column(stack(Space::Md, Align::Stretch)))?;
   root.insert(&label(logic::heading(gifs.len()), TextStyle::Heading)?, None);
   root.insert(
      &label(
         format!("{from} Copy working checks each GIF first and leaves out the dead ones."),
         TextStyle::Muted,
      )?,
      None,
   );
   let tools = node(STATIC, &Component::Row(Stack {
      gap:   Space::Sm,
      align: Align::Center,
      wrap:  true,
   }))?;
   tools.insert(&button(COPY_ALL, "Copy all links")?, None);
   tools.insert(&button(COPY_WORKING, "Copy working links")?, None);
   tools.insert(&button(COPY_BROKEN, "Copy broken links")?, None);
   tools.insert(&button(RELOAD, "Read again")?, None);
   root.insert(&tools, None);
   if shown > 0 && !gifs.is_empty() {
      let list = node(STATIC, &Component::Scroll(Scroll {
         max_height: None,
         columns:    1,
      }))?;
      for (index, gif) in gifs.iter().take(shown).enumerate() {
         let tag = ROWS + u32::try_from(index * 2).unwrap_or(u32::MAX - ROWS - 1);
         let row = node(STATIC, &Component::Row(stack(Space::Sm, Align::Center)))?;
         row.insert(&button(tag, "Copy")?, None);
         row.insert(&button(tag + 1, "Open")?, None);
         row.insert(&label(logic::cut(gif.link(media), 90), TextStyle::Body)?, None);
         list.insert(&row, None);
      }
      if gifs.len() > shown {
         let more = gifs.len() - shown;
         list.insert(&label(format!("{more} more, in the copied list"), TextStyle::Muted)?, None);
      }
      root.insert(&list, None);
   }
   let mounted = open_page("Favourite GIFs", &root).map_err(|err| format!("{err:?}"))?;
   STATE.with_borrow_mut(|state| state.page = Some(mounted));
   Ok(())
}

async fn read_and_show() -> Result<(), String> {
   read().await?;
   show()
}

fn declare() -> Result<(), String> {
   let name = logic::command_name(&Options::load().name).unwrap_or_else(|| "savegifs".to_owned());
   STATE.with_borrow_mut(|state| state.command = None);
   let command = declare_command(
      COMMAND,
      &name,
      "Lists your favourite GIFs so you can copy every link",
      None,
      &CommandShape::Options(Vec::new()),
   )
   .map_err(|err| format!("/{name}: {err:?}"))?;
   STATE.with_borrow_mut(|state| state.command = Some(command));
   Ok(())
}

/// Adds or removes the GIF picker rows to match the setting.
fn menu() -> Result<(), String> {
   STATE.with_borrow_mut(|state| state.menu.clear());
   if !Options::load().menu {
      return Ok(());
   }
   let row = |label: &str| Choice {
      label:  label.to_owned(),
      icon:   None,
      danger: false,
   };
   let rows = vec![
      add_gif_action(GIF_LIST, &row("Favourite GIFs list")).map_err(|err| format!("{err:?}"))?,
      add_gif_action(GIF_COPY, &row("Copy GIF link")).map_err(|err| format!("{err:?}"))?,
   ];
   STATE.with_borrow_mut(|state| state.menu = rows);
   Ok(())
}

struct SaveFavoriteGifs;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [gateway, discord_read, http],
   description: "Copies every favourite GIF link, or only the ones that still load",
   version: "0.1.0",
   author: "DavidHiFi",
)]
impl Plugin for SaveFavoriteGifs {
   async fn init() -> Result<(), String> {
      declare()?;
      // An older host without the GIF menu still gets the command.
      if let Err(err) = menu() {
         sunbird::plugin::log::write(
            sunbird::plugin::log::Level::Info,
            &format!("no GIF menu rows: {err}"),
         );
      }
      Ok(())
   }

   async fn setting_changed(key: OptionsKey, _settings: Options) {
      let result = match key {
         OptionsKey::Name => declare(),
         OptionsKey::Menu => menu(),
         OptionsKey::Newest | OptionsKey::Links | OptionsKey::Shown => {
            let open = STATE.with_borrow(|state| state.page.is_some());
            let newest = Options::load().newest;
            STATE.with_borrow_mut(|state| logic::sort(&mut state.gifs, newest));
            if open { show() } else { Ok(()) }
         },
         _ => Ok(()),
      };
      if let Err(err) = result {
         toast(&format!("Save Favorite GIFs: {err}"));
      }
   }

   async fn invoked(_tag: u32, _invocation: Invocation, _place: Place) -> Outcome {
      match read_and_show().await {
         Ok(()) => Outcome::None,
         Err(err) => Outcome::Reply(format!("Could not open your favourite GIFs: {err}")),
      }
   }

   async fn gif_action(tag: u32, gif: PickedGif) {
      match tag {
         GIF_LIST => {
            if let Err(err) = read_and_show().await {
               toast(&format!("Could not open your favourite GIFs: {err}"));
            }
         },
         GIF_COPY => {
            let media = Options::load().links == Links::Media;
            let link = match gif.src {
               Some(src) if media && !src.is_empty() => src,
               _ => gif.url,
            };
            copy(&link);
            toast("Copied the GIF link");
         },
         _ => {},
      }
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if tag == PAGE && matches!(event, Event::Dismissed) {
         STATE.with_borrow_mut(|state| state.page = None);
         return;
      }
      if !matches!(event, Event::Press) {
         return;
      }
      match tag {
         COPY_ALL => copy_all(),
         COPY_WORKING => check(false).await,
         COPY_BROKEN => check(true).await,
         RELOAD => match read_and_show().await {
            Ok(()) => toast("Read your favourite GIFs again"),
            Err(err) => toast(&format!("Could not read your favourite GIFs: {err}")),
         },
         tag if tag >= ROWS => {
            let index = ((tag - ROWS) / 2) as usize;
            let open = (tag - ROWS) % 2 == 1;
            let media = Options::load().links == Links::Media;
            let Some(gif) = STATE.with_borrow(|state| state.gifs.get(index).cloned()) else {
               return;
            };
            if open {
               if let Err(err) = open_url(gif.link(media)) {
                  toast(&format!("Could not open the link: {err:?}"));
               }
            } else {
               copy(gif.link(media));
               toast("Copied the GIF link");
            }
         },
         _ => {},
      }
   }
}
