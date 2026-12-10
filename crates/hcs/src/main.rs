//! `cargo hcs <command>`: builds, packs and installs the HaloCord-Sunbird plugins.
//!
//! - `build [--dev] [plugin...]` packs every plugin (or the named ones) into `dist/`.
//! - `install [plugin...]` hot-loads them through Sunbird's debug shell when it runs,
//!   or copies them into Sunbird's plugin folder for its next start.
//! - `status` asks the debug shell whether Sunbird is up.
//! - `list` names the plugins.
//!
//! Every program it starts runs without a window.

use std::{
   env,
   fs,
   io::{
      Read,
      Write,
   },
   net::{
      SocketAddr,
      TcpStream,
   },
   path::{
      Path,
      PathBuf,
   },
   process::{
      Command,
      ExitCode,
   },
   time::Duration,
};

/// The Sunbird commit the plugins build against; plugin-pack comes from the same one.
const SUNBIRD_REV: &str = "19fe2220b6dcb145f8759cbd8ea95a6a32f3d43f";
const BINARYEN: &str = "version_134.a";
const SHELL: &str = "127.0.0.1:4242";

type Result<T = ()> = std::result::Result<T, String>;

fn main() -> ExitCode {
   let args: Vec<String> = env::args().skip(1).collect();
   let root = root();
   let outcome = match args.first().map(String::as_str) {
      Some("build") => build(&root, &args[1..]),
      Some("install") => install(&root, &args[1..]),
      Some("status") => status(),
      Some("list") => plugins(&root, &[]).map(|found| {
         for plugin in found {
            println!("{}", name(&plugin));
         }
      }),
      _ => {
         eprintln!("usage: cargo hcs build [--dev] [plugin...] | install [plugin...] | status | list");
         return ExitCode::from(2);
      },
   };
   match outcome {
      Ok(()) => ExitCode::SUCCESS,
      Err(why) => {
         eprintln!("hcs: {why}");
         ExitCode::FAILURE
      },
   }
}

fn root() -> PathBuf {
   Path::new(env!("CARGO_MANIFEST_DIR"))
      .ancestors()
      .nth(2)
      .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn name(dir: &Path) -> String {
   dir.file_name()
      .map(|name| name.to_string_lossy().into_owned())
      .unwrap_or_default()
}

/// Names in the `members = [ ... ]` list of the plugin workspace manifest.
fn members(manifest: &str) -> Vec<String> {
   let Some(start) = manifest.find("members") else { return Vec::new() };
   let rest = &manifest[start..];
   let (Some(open), Some(close)) = (rest.find('['), rest.find(']')) else { return Vec::new() };
   rest[open + 1..close]
      .lines()
      .map(|line| line.split('#').next().unwrap_or_default())
      .flat_map(|line| line.split(','))
      .map(|item| item.trim().trim_matches('"').to_owned())
      .filter(|item| !item.is_empty())
      .collect()
}

/// The Rust plugins listed in `plugins/Cargo.toml`, filtered to `wanted` when given.
fn plugins(root: &Path, wanted: &[String]) -> Result<Vec<PathBuf>> {
   let dir = root.join("plugins");
   let manifest = dir.join("Cargo.toml");
   let text = fs::read_to_string(&manifest).map_err(|err| format!("{}: {err}", manifest.display()))?;
   let mut found: Vec<PathBuf> = members(&text)
      .into_iter()
      .map(|member| dir.join(member))
      .filter(|path| path.join("Cargo.toml").is_file())
      .filter(|path| wanted.is_empty() || wanted.contains(&name(path)))
      .collect();
   found.sort();
   if let Some(missing) = wanted.iter().find(|want| !found.iter().any(|path| &name(path) == *want)) {
      return Err(format!("no plugin called {missing}"));
   }
   if found.is_empty() {
      return Err("no plugins found".to_owned());
   }
   Ok(found)
}

/// A command that opens no console window of its own.
fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
   #[cfg_attr(not(windows), allow(unused_mut))]
   let mut command = Command::new(program);
   #[cfg(windows)]
   {
      use std::os::windows::process::CommandExt;
      const CREATE_NO_WINDOW: u32 = 0x0800_0000;
      command.creation_flags(CREATE_NO_WINDOW);
   }
   command
}

fn run(command: &mut Command, what: &str) -> Result {
   let status = command.status().map_err(|err| format!("{what}: {err}"))?;
   if status.success() {
      Ok(())
   } else {
      Err(format!("{what} failed ({status})"))
   }
}

fn exe(name: &str) -> String {
   if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() }
}

fn on_path(program: &str) -> Option<PathBuf> {
   env::split_paths(&env::var_os("PATH")?)
      .map(|dir| dir.join(program))
      .find(|path| path.is_file())
}

/// plugin-pack from the pinned Sunbird commit, installed into `.tools` once.
fn plugin_pack(tools: &Path) -> Result<PathBuf> {
   let pack = tools.join("bin").join(exe("plugin-pack"));
   if pack.is_file() {
      return Ok(pack);
   }
   println!("hcs: installing plugin-pack from Sunbird {}", &SUNBIRD_REV[..7]);
   run(
      quiet("cargo")
         .env_remove("RUSTUP_TOOLCHAIN")
         .args(["install", "--locked", "--quiet", "--git", "https://github.com/sunbird-tools/sunbird"])
         .args(["--rev", SUNBIRD_REV, "plugin-pack", "--root"])
         .arg(tools),
      "cargo install plugin-pack",
   )?;
   Ok(pack)
}

/// wasm-opt from `WASM_OPT`, the PATH, or a Binaryen release unpacked into `.tools`.
fn wasm_opt(tools: &Path) -> Result<PathBuf> {
   if let Some(set) = env::var_os("WASM_OPT") {
      return Ok(PathBuf::from(set));
   }
   if let Some(found) = on_path(&exe("wasm-opt")) {
      return Ok(found);
   }
   let local = tools.join(format!("binaryen-{BINARYEN}")).join("bin").join(exe("wasm-opt"));
   if local.is_file() {
      return Ok(local);
   }
   let platform = match (env::consts::OS, env::consts::ARCH) {
      ("windows", "x86_64") => "x86_64-windows",
      ("linux", "x86_64") => "x86_64-linux",
      ("linux", "aarch64") => "aarch64-linux",
      ("macos", "aarch64") => "arm64-macos",
      ("macos", "x86_64") => "x86_64-macos",
      (os, arch) => return Err(format!("no Binaryen download for {os} {arch}; set WASM_OPT")),
   };
   let file = format!("binaryen-{BINARYEN}-{platform}.tar.gz");
   let url = format!("https://github.com/WebAssembly/binaryen/releases/download/{BINARYEN}/{file}");
   println!("hcs: downloading Binaryen {BINARYEN}");
   fs::create_dir_all(tools).map_err(|err| err.to_string())?;
   let archive = tools.join(&file);
   run(quiet("curl").args(["-fsSL", "-o"]).arg(&archive).arg(&url), "curl")?;
   run(quiet("tar").arg("-xzf").arg(&archive).arg("-C").arg(tools), "tar")?;
   let _ = fs::remove_file(&archive);
   if local.is_file() { Ok(local) } else { Err(format!("{} missing after unpacking", local.display())) }
}

fn build(root: &Path, args: &[String]) -> Result {
   let dev = args.iter().any(|arg| arg == "--dev");
   let wanted: Vec<String> = args.iter().filter(|arg| !arg.starts_with("--")).cloned().collect();
   let found = plugins(root, &wanted)?;
   let tools = root.join(".tools");
   let pack = plugin_pack(&tools)?;
   let wasm_opt = wasm_opt(&tools)?;
   let dist = root.join("dist");
   fs::create_dir_all(&dist).map_err(|err| err.to_string())?;
   let mut command = quiet(pack);
   command
      .env_remove("RUSTUP_TOOLCHAIN")
      .env_remove("CARGO")
      .env_remove("CARGO_TARGET_DIR")
      .env("WASM_OPT", wasm_opt);
   if dev {
      command.arg("--dev");
   }
   run(command.args(&found).arg("--out").arg(&dist), "plugin-pack")?;
   for plugin in &found {
      let built = dist.join(format!("{}.wasm", name(plugin)));
      let size = fs::metadata(&built).map(|meta| meta.len()).unwrap_or(0);
      println!("hcs: {} {} KB", name(plugin), size.div_ceil(1024));
   }
   Ok(())
}

fn sunbird_home() -> Option<PathBuf> {
   let base = if cfg!(windows) {
      env::var_os("LOCALAPPDATA").map(PathBuf::from)
   } else {
      env::var_os("XDG_DATA_HOME")
         .map(PathBuf::from)
         .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
   }?;
   Some(base.join("DiscordPhoenix").join("sunbird"))
}

/// The debug shell's token, when Sunbird's developer shell is on. Never printed.
fn token() -> Option<String> {
   let text = fs::read_to_string(sunbird_home()?.join("debug-shell-token")).ok()?;
   let token = text.trim().to_owned();
   (!token.is_empty()).then_some(token)
}

/// One HTTP/1.1 request to the debug shell; returns the status code and body.
fn request(method: &str, path: &str, token: &str, body: &[u8]) -> Result<(u16, String)> {
   let addr: SocketAddr = SHELL.parse().map_err(|_| "bad shell address".to_owned())?;
   let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
      .map_err(|err| format!("Sunbird's debug shell is not answering on {SHELL} ({err})"))?;
   stream.set_read_timeout(Some(Duration::from_secs(30))).map_err(|err| err.to_string())?;
   let head = format!(
      "{method} {path} HTTP/1.1\r\nHost: {SHELL}\r\nX-Sunbird-Token: {token}\r\nContent-Type: \
       application/wasm\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
      body.len()
   );
   stream.write_all(head.as_bytes()).map_err(|err| err.to_string())?;
   stream.write_all(body).map_err(|err| err.to_string())?;
   let mut reply = Vec::new();
   stream.read_to_end(&mut reply).map_err(|err| err.to_string())?;
   let reply = String::from_utf8_lossy(&reply);
   let code = reply
      .split_whitespace()
      .nth(1)
      .and_then(|code| code.parse().ok())
      .ok_or_else(|| "the debug shell sent no status".to_owned())?;
   let body = reply.split_once("\r\n\r\n").map_or("", |(_, body)| body).trim().to_owned();
   Ok((code, body))
}

fn install(root: &Path, args: &[String]) -> Result {
   let found = plugins(root, args)?;
   let dist = root.join("dist");
   let live = token();
   for plugin in &found {
      let name = name(plugin);
      let file = dist.join(format!("{name}.wasm"));
      let bytes = fs::read(&file)
         .map_err(|err| format!("{}: {err} (run `cargo hcs build` first)", file.display()))?;
      if let Some(token) = &live {
         match request("PUT", &format!("/plugins/{name}"), token, &bytes) {
            Ok((200..=299, _)) => {
               println!("hcs: {name} loaded into the running Sunbird");
               continue;
            },
            Ok((code, body)) => return Err(format!("{name}: debug shell answered {code}: {body}")),
            Err(why) => println!("hcs: {why}; copying instead"),
         }
      }
      let home = sunbird_home().ok_or_else(|| "no Sunbird folder on this system".to_owned())?;
      let folder = home.join("plugins");
      fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
      fs::write(folder.join(format!("{name}.wasm")), &bytes).map_err(|err| err.to_string())?;
      println!("hcs: {name} copied; it loads the next time Sunbird starts");
   }
   Ok(())
}

fn status() -> Result {
   let token = token().ok_or_else(|| "the debug shell is off (no token file)".to_owned())?;
   let (code, body) = request("GET", "/health", &token, &[])?;
   println!("hcs: debug shell {code}: {body}");
   Ok(())
}

#[cfg(test)]
mod tests {
   use super::members;

   #[test]
   fn reads_the_member_list() {
      let manifest = "[workspace]\n# note\nmembers  = [\n   \"hc-a\",\n   \"hc-b\", # comment\n]\nresolver = \"3\"\n";
      assert_eq!(members(manifest), ["hc-a", "hc-b"]);
      assert_eq!(members("members = [\"hc-a\", \"hc-b\"]"), ["hc-a", "hc-b"]);
      assert!(members("[workspace]").is_empty());
   }
}
