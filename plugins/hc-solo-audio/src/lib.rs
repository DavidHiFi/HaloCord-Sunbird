mod logic;

use std::cell::{
   Cell,
   RefCell,
};

use sunbird::plugin::{
   host::current_user,
   log::{
      Level,
      write,
   },
   ui::{
      Action,
      Choice,
      MenuAction,
      MenuTarget,
      add_menu_action,
      toast,
   },
   voice,
};

const SOLO: u32 = 1;
const STOP: u32 = 2;

thread_local! {
   /// Who is soloed now, if anyone.
   static SOLOED: Cell<Option<u64>> = const { Cell::new(None) };
   static ROWS: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) };
}

fn row(tag: u32, label: &str) -> Option<Action> {
   add_menu_action(tag, MenuTarget::User, &MenuAction {
      row:         Choice {
         label:  label.to_owned(),
         icon:   None,
         danger: false,
      },
      priority:    0,
      conditional: true,
      children:    Vec::new(),
   })
   .inspect_err(|err| write(Level::Info, &format!("hc-solo-audio: no menu row: {}", err.name())))
   .ok()
}

fn failed(err: &voice::VoiceError) {
   let note = match err {
      voice::VoiceError::NotConnected => "Solo Audio: join a voice channel first",
      voice::VoiceError::NotOnThisPlatform => "Solo Audio works in the desktop app only",
      _ => "Solo Audio: the voice engine said no",
   };
   toast(note);
}

struct SoloAudio;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [voice],
   description: "Adds Solo on people in your voice channel, which mutes everyone else for you only",
   version: "0.1.0",
   author: "DavidHiFi",
)]
impl Plugin for SoloAudio {
   async fn init() -> Result<(), String> {
      let rows = [row(SOLO, "Solo"), row(STOP, "Stop solo")].into_iter().flatten().collect();
      ROWS.with_borrow_mut(|held| *held = rows);
      Ok(())
   }

   fn menu_action_visible(tag: u32, _target: MenuTarget, id: u64) -> bool {
      let soloed = SOLOED.get();
      if tag == SOLO { soloed != Some(id) && current_user() != Some(id) } else { soloed.is_some() }
   }

   async fn menu_action(tag: u32, _child: Option<u32>, _target: MenuTarget, id: u64) {
      if tag == STOP {
         match voice::solo(None).await {
            Ok(changed) => toast(&logic::stop_note(changed.len())),
            Err(err) => failed(&err),
         }
         SOLOED.set(None);
         return;
      }
      if SOLOED.get().is_some() {
         let _ = voice::solo(None).await;
      }
      match voice::solo(Some(id)).await {
         Ok(changed) => {
            SOLOED.set(Some(id));
            toast(&logic::solo_note(changed.len()));
         },
         Err(err) => {
            SOLOED.set(None);
            failed(&err);
         },
      }
   }
}
