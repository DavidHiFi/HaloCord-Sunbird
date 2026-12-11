//! StreamProof: keeps Halo's stream preview, the still people see before they watch, from being
//! uploaded. Phoenix sends it with `POST /streams/{key}/preview`; while "Hide your stream's
//! preview" is on, that request is dropped before it leaves. The rest of HaloCord's StreamProof
//! (streamer mode's hidden invites, personal details, sounds and notifications) is Phoenix's own
//! Streamer Mode; see the README.

mod logic;

use std::cell::{
   Cell,
   RefCell,
};

use exports::sunbird::plugin::discord_write_handler::RequestVerdict;
use sunbird::plugin::{
   discord::{
      Endpoint,
      Interceptor,
      Method,
      Pattern,
      Request,
      Route,
   },
   discord_write::intercept_requests,
   entities::Body,
   log::{
      Level,
      write,
   },
};

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "hidePreview",
      title = "Hide your stream's preview",
      description = "No still of your stream is uploaded, so people see no preview before they \
                     watch. Wins over StreamEnhancer's custom preview. A still already uploaded \
                     stays until the stream ends",
      default = false
   )]
   hide_preview: bool,
}

thread_local! {
   static HOOK: RefCell<Option<Interceptor>> = const { RefCell::new(None) };
   static DROPPED: Cell<u32> = const { Cell::new(0) };
}

struct StreamProof;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [discord_write],
   description: "Hides your Go Live preview from others: no still of your stream is uploaded",
   version: "0.1.0",
   author: "Halo",
)]
impl Plugin for StreamProof {
   async fn init() -> Result<(), String> {
      let hook = intercept_requests(0, &Route {
         method:   Some(Method::Post),
         endpoint: Endpoint::Path(Pattern {
            prefix: "/streams/".to_owned(),
            suffix: Some("/preview".to_owned()),
         }),
      });
      HOOK.set(Some(hook));
      Ok(())
   }

   fn discord_request(_tag: u32, request: Request, _body: &Body) -> RequestVerdict {
      if request.method != Method::Post
         || !logic::is_preview_upload("POST", &request.path)
         || !Options::load().hide_preview
      {
         return RequestVerdict::Keep;
      }
      let count = DROPPED.get().saturating_add(1);
      DROPPED.set(count);
      if logic::log_drop(count) {
         write(Level::Info, &format!("stream-proof: kept your stream's preview from being uploaded ({count} so far)"));
      }
      RequestVerdict::Drop
   }
}
