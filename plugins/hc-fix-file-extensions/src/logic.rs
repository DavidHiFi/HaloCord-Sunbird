//! Which file endings get swapped for one Discord can preview.

/// Each ending Discord can preview, with the endings that become it.
const MAP: [(&str, &[&str]); 7] = [
   ("ogg", &["ogv", "oga", "ogx", "ogm", "spx", "aac", "wma"]),
   ("jpg", &[
      "jpe", "jif", "jfi", "pjpeg", "pjp", "bmp", "tiff", "tif",
   ]),
   ("svg", &["svgz", "ai", "eps"]),
   ("mp4", &[
      "m4v", "m4r", "m4p", "avi", "mkv", "wmv", "flv", "3gp",
   ]),
   ("m4a", &["m4b", "aiff"]),
   ("mov", &["movie", "qt", "asf", "rm", "rmvb"]),
   ("png", &["ico", "cur"]),
];

/// Two-part endings kept whole, like `.tar.gz`.
const TAR: [&str; 5] = [".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst", ".tar.lz"];

/// Extra swaps written as `.webp=.png, heic=jpg`.
pub fn extra(text: &str) -> Vec<(String, String)> {
   text
      .split([',', ';', '\n'])
      .filter_map(|pair| {
         let (from, to) = pair.split_once('=')?;
         let clean = |ext: &str| ext.trim().trim_start_matches('.').to_ascii_lowercase();
         let (from, to) = (clean(from), clean(to));
         (!from.is_empty()
            && !to.is_empty()
            && !from.contains(['/', '\\'])
            && !to.contains(['/', '\\']))
         .then_some((from, to))
      })
      .collect()
}

/// The new name for `name`, or `None` when it is fine as it is.
pub fn fixed(name: &str, built_in: bool, extra: &[(String, String)]) -> Option<String> {
   let lower = name.to_ascii_lowercase();
   if TAR.iter().any(|tar| lower.ends_with(tar)) {
      return None;
   }
   let dot = name.rfind('.')?;
   let (stem, ext) = (&name[..dot], lower[dot + 1..].to_owned());
   let target = extra
      .iter()
      .find(|(from, _)| *from == ext)
      .map(|(_, to)| to.clone())
      .or_else(|| {
         built_in.then(|| {
            MAP.iter()
               .find(|(_, from)| from.contains(&ext.as_str()))
               .map(|(to, _)| (*to).to_owned())
         })?
      })?;
   (target != ext).then(|| format!("{stem}.{target}"))
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn swaps_known_endings() {
      assert_eq!(fixed("clip.mkv", true, &[]).as_deref(), Some("clip.mp4"));
      assert_eq!(fixed("Shot.BMP", true, &[]).as_deref(), Some("Shot.jpg"));
      assert_eq!(fixed("song.aac", true, &[]).as_deref(), Some("song.ogg"));
      assert_eq!(fixed("photo.png", true, &[]), None);
      assert_eq!(fixed("noext", true, &[]), None);
      assert_eq!(fixed("backup.tar.gz", true, &[]), None);
      assert_eq!(fixed("clip.mkv", false, &[]), None);
   }

   #[test]
   fn extra_swaps_win() {
      let more = extra(".webp=.png, heic = JPG ; bad, a/b=c");
      assert_eq!(more, vec![
         ("webp".into(), "png".into()),
         ("heic".into(), "jpg".into())
      ]);
      assert_eq!(fixed("a.WEBP", true, &more).as_deref(), Some("a.png"));
      assert_eq!(
         fixed("a.mkv", true, &[("mkv".into(), "webm".into())]).as_deref(),
         Some("a.webm")
      );
   }
}
