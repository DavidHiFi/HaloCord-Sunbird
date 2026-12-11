//! StreamEnhancer's native library, loaded by the `hc-halo-stream` plugin through Sunbird's
//! `native` grant.
//!
//! `hc_stream_preview` reads Halo's preview picture (a wasm plugin can't read files) and gives it
//! back as the `data:` URI Discord's preview upload carries ([`preview`]).
//!
//! `hc_stream_engine` finds the engine's video send bit rate limits ([`locate`]), hooks them on its
//! first call, and sets the Go Live cap ([`cap`]). With no cap set the hook passes Discord's values
//! through unchanged; it only reads them.

pub mod cap;
pub mod locate;
pub mod preview;

use std::{
   ffi::c_void,
   fs,
   panic::{
      AssertUnwindSafe,
      catch_unwind,
   },
   path::PathBuf,
   sync::{
      Mutex,
      PoisonError,
      atomic::{
         AtomicPtr,
         AtomicU64,
         AtomicUsize,
         Ordering,
      },
   },
   time::Duration,
};

/// The head of Sunbird's `Api` (version 1), up to the fields this library uses. Sunbird passes a
/// pointer to its full struct; only these leading fields are read.
#[repr(C)]
pub struct Api {
   version: u32,
   context: usize,
   log:     unsafe extern "C" fn(context: usize, level: u32, text: *const u8, len: usize),
   hook: unsafe extern "C" fn(
      context: usize,
      target: *mut c_void,
      detour: *mut c_void,
      original: *mut *mut c_void,
   ) -> i32,
   unhook:  unsafe extern "C" fn(context: usize, target: *mut c_void) -> i32,
}

type Reply = unsafe extern "C" fn(slot: *mut c_void, bytes: *const u8, len: usize);

type HookFn = unsafe extern "C" fn(
   context: usize,
   target: *mut c_void,
   detour: *mut c_void,
   original: *mut *mut c_void,
) -> i32;
/// The engine's limits function: writes `{least, start, most}` bit/s through `out` for the video
/// send stream whose state is `state`. Its own code takes `out` in rdi and `state` in rsi and
/// returns nothing in a register, as a C function of this signature does.
type LimitsFn = unsafe extern "C" fn(out: *mut u64, state: *const c_void);

static CONTEXT: AtomicUsize = AtomicUsize::new(0);
static LOG: AtomicUsize = AtomicUsize::new(0);
static HOOK: AtomicUsize = AtomicUsize::new(0);
static UNHOOK: AtomicUsize = AtomicUsize::new(0);

/// The trampoline to the engine's own limits function, written by ShadowHook before the hook goes
/// live and never cleared, so a call that entered just before an unload still finds it.
static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
/// The cap in bit/s, 0 for Discord's own.
static CAP: AtomicU64 = AtomicU64::new(0);
/// Discord's lower default read from its code (3.5 Mbit/s in 2.0.100825).
static SD_DEFAULT: AtomicU64 = AtomicU64::new(u64::MAX);
/// Calls inside the detour right now, so `unload` can let them leave.
static INSIDE: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
static LAST_MOST: AtomicU64 = AtomicU64::new(0);
static LAST_RAISED: AtomicU64 = AtomicU64::new(0);
/// What the locator found, with the library's load address, once it ran; and whether the hook is
/// on in this `init`'s session.
/// The limits found, the library's load address and the function's address; or why not.
type Found = Result<(locate::Limits, usize, usize), String>;
static FOUND: Mutex<Option<Found>> = Mutex::new(None);
static HOOKED: Mutex<bool> = Mutex::new(false);

pub(crate) const WARN: u32 = 1;
pub(crate) const INFO: u32 = 2;

pub(crate) fn log(level: u32, text: &str) {
   let (context, log) = (CONTEXT.load(Ordering::Acquire), LOG.load(Ordering::Acquire));
   if log == 0 {
      return;
   }
   // SAFETY: `LOG` holds the `log` function Sunbird passed to `init`, which stays valid while the
   // runtime lives; the text is UTF-8 of `len` bytes.
   unsafe {
      let log: unsafe extern "C" fn(usize, u32, *const u8, usize) = std::mem::transmute(log);
      log(context, level, text.as_ptr(), text.len());
   }
}

/// Sunbird calls this after loading the library. Nothing is hooked here.
///
/// # Safety
///
/// `api` is null or points at Sunbird's `Api`, valid for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sunbird_native_init(api: *const Api) -> i32 {
   if api.is_null() {
      return 1;
   }
   // SAFETY: checked non-null; Sunbird keeps it valid for the call.
   let api = unsafe { &*api };
   if api.version < 1 {
      return 1;
   }
   CONTEXT.store(api.context, Ordering::Release);
   LOG.store(api.log as usize, Ordering::Release);
   HOOK.store(api.hook as usize, Ordering::Release);
   UNHOOK.store(api.unhook as usize, Ordering::Release);
   // Sunbird took any earlier session's hooks off; the cap starts off again.
   *HOOKED.lock().unwrap_or_else(PoisonError::into_inner) = false;
   CAP.store(0, Ordering::Release);
   0
}

/// Sunbird calls this before it unloads or reloads the plugin, then takes the hooks off.
#[unsafe(no_mangle)]
pub extern "C" fn sunbird_native_unload() {
   CAP.store(0, Ordering::Release);
   // Let calls already inside the detour leave before Sunbird detaches the hook. One that enters
   // later still finds its trampoline: ShadowHook keeps a freed trampoline 15 s before reusing it.
   for _ in 0..1000 {
      if INSIDE.load(Ordering::Acquire) == 0 {
         break;
      }
      std::thread::sleep(Duration::from_millis(1));
   }
   *HOOKED.lock().unwrap_or_else(PoisonError::into_inner) = false;
   LOG.store(0, Ordering::Release);
}

/// The detour on the engine's limits function: runs Discord's own, notes the most it gave, and
/// raises it to the cap when one is set.
///
/// # Safety
///
/// Called only by the engine in place of its limits function, with that function's arguments.
unsafe extern "C" fn limits_detour(out: *mut u64, state: *const c_void) {
   INSIDE.fetch_add(1, Ordering::AcqRel);
   let original = ORIGINAL.load(Ordering::Acquire);
   if !original.is_null() {
      // SAFETY: `ORIGINAL` is ShadowHook's trampoline to the function this detour replaces, which
      // has this signature (see `LimitsFn`); the arguments are the engine's own.
      unsafe {
         let original: LimitsFn = std::mem::transmute(original);
         original(out, state);
      }
      if !out.is_null() {
         // SAFETY: the engine's function just wrote three `u64`s at `out`.
         let most = unsafe { out.add(2).read() };
         CALLS.fetch_add(1, Ordering::Relaxed);
         LAST_MOST.store(most, Ordering::Relaxed);
         let cap = CAP.load(Ordering::Acquire);
         if let Some(raised) = cap::raised(most, cap, SD_DEFAULT.load(Ordering::Relaxed)) {
            // SAFETY: as above; the slot is the engine's own result.
            unsafe { out.add(2).write(raised) };
            LAST_RAISED.store(raised, Ordering::Relaxed);
         }
      }
   }
   INSIDE.fetch_sub(1, Ordering::AcqRel);
}

/// One line of `/proc/self/maps` for the media library: start, end, permissions, file offset,
/// inode, path.
struct Mapping {
   start:  usize,
   end:    usize,
   exec:   bool,
   offset: usize,
   inode:  u64,
   path:   String,
}

/// `libdiscord_media_core.so`'s mappings in this process.
fn media_mappings() -> Result<Vec<Mapping>, String> {
   let maps = fs::read_to_string("/proc/self/maps").map_err(|err| format!("no maps: {err}"))?;
   Ok(maps
      .lines()
      .filter(|line| line.ends_with("/libdiscord_media_core.so"))
      .filter_map(|line| {
         let mut fields = line.split_whitespace();
         let (start, end) = fields.next()?.split_once('-')?;
         let perms = fields.next()?;
         let offset = usize::from_str_radix(fields.next()?, 16).ok()?;
         let _device = fields.next()?;
         let inode = fields.next()?.parse().ok()?;
         Some(Mapping {
            start: usize::from_str_radix(start, 16).ok()?,
            end: usize::from_str_radix(end, 16).ok()?,
            exec: perms.as_bytes().get(2) == Some(&b'x'),
            offset,
            inode,
            path: line[line.find('/')?..].to_owned(),
         })
      })
      .collect())
}

/// Finds the limits function: in the library's file (whose bytes never change, unlike its code
/// in memory, which hooks rewrite), then its address through the mapping that holds that part of
/// the file. Only a success is kept, so a later call tries again.
fn found() -> Found {
   let mut found = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
   if let Some(Ok(found)) = found.as_ref() {
      return Ok(*found);
   }
   let mappings = media_mappings()?;
   let base = mappings
      .iter()
      .find(|map| map.offset == 0)
      .map(|map| map.start)
      .ok_or("libdiscord_media_core.so is not loaded")?;
   let (path, inode) = mappings
      .first()
      .map(|map| (map.path.clone(), map.inode))
      .ok_or("no path")?;
   // The file opened must be the one mapped: an update that replaced it since has another inode.
   let (file_offset, limits) = locate::find_in_file(std::path::Path::new(&path), inode)?;
   let file_offset = usize::try_from(file_offset).map_err(|_| "offset out of range")?;
   let target = mappings
      .iter()
      .find(|map| {
         map.exec
            && map.inode == inode
            && map.offset <= file_offset
            && file_offset < map.offset + (map.end - map.start)
      })
      .map(|map| map.start + (file_offset - map.offset))
      .ok_or("the function's part of the library is not mapped executable")?;
   let result = (limits, base, target);
   *found = Some(Ok(result));
   Ok(result)
}

/// Hooks the limits function if it isn't yet, and answers what was found as JSON.
fn engine(cap_kbps: Option<u64>) -> String {
   // Discord's own cap needs no hook: `cap=0` never installs one, it only lowers a raised cap.
   if cap_kbps == Some(0) && !*HOOKED.lock().unwrap_or_else(PoisonError::into_inner) {
      CAP.store(0, Ordering::Release);
      return "{\"hooked\":false,\"cap\":0}".to_owned();
   }
   let (limits, base, target) = match found() {
      Ok(found) => found,
      Err(err) => return format!("{{\"found\":false,\"why\":{err:?}}}"),
   };
   SD_DEFAULT.store(u64::from(limits.sd_default), Ordering::Relaxed);
   let mut hooked = HOOKED.lock().unwrap_or_else(PoisonError::into_inner);
   if !*hooked {
      let hook = HOOK.load(Ordering::Acquire);
      if hook == 0 {
         return "{\"found\":true,\"hooked\":false,\"why\":\"no init\"}".to_owned();
      }
      // SAFETY: `HOOK` is Sunbird's `hook` from `init`; `target` starts the limits function
      // (every landmark checked by `locate::find`) and the detour has its signature. ShadowHook
      // writes the trampoline into `ORIGINAL` before the jump goes live.
      let status = unsafe {
         let hook: HookFn = std::mem::transmute(hook);
         hook(
            CONTEXT.load(Ordering::Acquire),
            target as *mut c_void,
            limits_detour as *mut c_void,
            ORIGINAL.as_ptr(),
         )
      };
      if status != 0 || ORIGINAL.load(Ordering::Acquire).is_null() {
         log(WARN, &format!("stream: hooking the bit rate limits failed ({status})"));
         return format!("{{\"found\":true,\"hooked\":false,\"why\":\"hook status {status}\"}}");
      }
      *hooked = true;
      log(
         INFO,
         &format!(
            "stream: hooked the video bit rate limits at media+{:#x}; Discord's own most is {} \
             bit/s over 720p or 30 fps, {} otherwise, under a ceiling of {}",
            target - base,
            limits.hd_default,
            limits.sd_default,
            limits.ceiling
         ),
      );
   }
   if let Some(kbps) = cap_kbps {
      CAP.store(cap::cap_from_kbps(kbps), Ordering::Release);
   }
   format!(
      "{{\"found\":true,\"hooked\":true,\"function\":\"media+{:#x}\",\"discordHd\":{},\
       \"discordSd\":{},\"ceiling\":{},\"cap\":{},\"calls\":{},\"lastMost\":{},\"lastRaised\":{}}}",
      target - base,
      limits.hd_default,
      limits.sd_default,
      limits.ceiling,
      CAP.load(Ordering::Acquire),
      CALLS.load(Ordering::Relaxed),
      LAST_MOST.load(Ordering::Relaxed),
      LAST_RAISED.load(Ordering::Relaxed),
   )
}

/// Takes the hook off (for a check run from the debug console, whose hooks Sunbird keeps until it
/// restarts). Calls already inside leave first.
fn unhook() -> String {
   let mut hooked = HOOKED.lock().unwrap_or_else(PoisonError::into_inner);
   if !*hooked {
      return "{\"hooked\":false}".to_owned();
   }
   let Ok((_, _, target)) = found() else {
      return "{\"hooked\":false}".to_owned();
   };
   CAP.store(0, Ordering::Release);
   let unhook = UNHOOK.load(Ordering::Acquire);
   if unhook == 0 {
      return "{\"hooked\":true,\"why\":\"no init\"}".to_owned();
   }
   for _ in 0..1000 {
      if INSIDE.load(Ordering::Acquire) == 0 {
         break;
      }
      std::thread::sleep(Duration::from_millis(1));
   }
   // SAFETY: `UNHOOK` is Sunbird's `unhook` from `init`, for the target this library hooked.
   let status = unsafe {
      let unhook: unsafe extern "C" fn(usize, *mut c_void) -> i32 = std::mem::transmute(unhook);
      unhook(CONTEXT.load(Ordering::Acquire), target as *mut c_void)
   };
   if status == 0 {
      *hooked = false;
   }
   format!("{{\"hooked\":{},\"unhookStatus\":{status}}}", status != 0)
}

/// `cap=KBPS` sets the Go Live cap (0 for Discord's own), `status` only reads; either hooks the
/// limits on first use. `unhook` takes the hook off. Answers JSON: what was found, Discord's own values read from its code, the
/// cap, and the last most a stream was given.
///
/// # Safety
///
/// Sunbird's export contract, as [`hc_stream_preview`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_stream_engine(
   arg: *const u8,
   len: usize,
   reply: Option<Reply>,
   slot: *mut c_void,
) {
   // SAFETY: forwarded from Sunbird.
   let arg = unsafe { argument(arg, len) }.trim().to_owned();
   let text = catch_unwind(AssertUnwindSafe(|| {
      if arg == "status" {
         engine(None)
      } else if arg == "unhook" {
         unhook()
      } else if let Some(kbps) = arg.strip_prefix("cap=").and_then(|v| v.parse::<u64>().ok()) {
         engine(Some(kbps))
      } else {
         "{\"error\":\"expected status or cap=KBPS\"}".to_owned()
      }
   }))
   .unwrap_or_else(|_| "{\"error\":\"panicked\"}".to_owned());
   // SAFETY: forwarded from Sunbird.
   unsafe { answer(reply, slot, text.as_bytes()) };
}

/// Hands `bytes` to Sunbird's `reply`.
///
/// # Safety
///
/// `reply` and `slot` are what Sunbird passed to the export being answered.
unsafe fn answer(reply: Option<Reply>, slot: *mut c_void, bytes: &[u8]) {
   if let Some(reply) = reply {
      // SAFETY: Sunbird's reply copies `len` bytes from `bytes` into `slot`.
      unsafe { reply(slot, bytes.as_ptr(), bytes.len()) };
   }
}

/// The argument Sunbird passed, as text.
///
/// # Safety
///
/// `arg` is null or points at `len` readable bytes.
unsafe fn argument<'a>(arg: *const u8, len: usize) -> &'a str {
   if arg.is_null() || len == 0 {
      return "";
   }
   // SAFETY: as the caller promised.
   let bytes = unsafe { std::slice::from_raw_parts(arg, len) };
   std::str::from_utf8(bytes).unwrap_or("")
}

/// Answers with the picture at the path in `arg` as `data:image/jpeg;base64,...`, or with
/// `error: ...` when it can't be read. A leading `~/` is the home folder.
///
/// # Safety
///
/// Sunbird's export contract: `arg` is `len` bytes, `reply` writes into `slot`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_stream_preview(
   arg: *const u8,
   len: usize,
   reply: Option<Reply>,
   slot: *mut c_void,
) {
   // SAFETY: forwarded from Sunbird.
   let path = unsafe { argument(arg, len) }.trim().to_owned();
   let made = catch_unwind(AssertUnwindSafe(|| {
      if path.is_empty() {
         return Err("no picture chosen".to_owned());
      }
      let home = std::env::var_os("HOME").map(PathBuf::from);
      preview::from_file(&preview::expand(&path, home.as_deref()))
   }))
   .unwrap_or_else(|_| Err("the picture's decoder failed".to_owned()));
   let text = match made {
      Ok(made) => made.uri,
      Err(err) => format!("error: {err}"),
   };
   // SAFETY: forwarded from Sunbird.
   unsafe { answer(reply, slot, text.as_bytes()) };
}

/// Answers with one line about the picture at the path in `arg`: its size and whether it goes as
/// it is, or why it can't be used. For the log when the setting changes.
///
/// # Safety
///
/// Sunbird's export contract, as [`hc_stream_preview`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_stream_preview_check(
   arg: *const u8,
   len: usize,
   reply: Option<Reply>,
   slot: *mut c_void,
) {
   // SAFETY: forwarded from Sunbird.
   let path = unsafe { argument(arg, len) }.trim().to_owned();
   let text = catch_unwind(AssertUnwindSafe(|| {
      let home = std::env::var_os("HOME").map(PathBuf::from);
      match preview::from_file(&preview::expand(&path, home.as_deref())) {
         Ok(made) => {
            let (width, height) = made.size;
            format!("ok: {width}x{height}, {} KB JPEG", made.bytes.div_ceil(1024))
         },
         Err(err) => format!("error: {err}"),
      }
   }))
   .unwrap_or_else(|_| "error: the picture's decoder failed".to_owned());
   // SAFETY: forwarded from Sunbird.
   unsafe { answer(reply, slot, text.as_bytes()) };
}
