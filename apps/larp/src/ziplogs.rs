//! `larp zip-logs`: bundles the latest logs and settings into a single `.zip`
//! with Windows profile paths redacted for bug reporting.

use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};

fn is_path_separator(ch: char) -> bool {
    matches!(ch, '\\' | '/')
}

/// Returns the suffix after a profile path, matching either Windows separator.
fn after_profile_path<'a>(input: &'a str, profile: &str) -> Option<&'a str> {
    if profile.is_empty() {
        return None;
    }
    let mut actual = input.chars();
    for expected in profile.chars() {
        let next = actual.next()?;
        if next.eq_ignore_ascii_case(&expected)
            || (is_path_separator(next) && is_path_separator(expected))
            || (!next.is_ascii() || !expected.is_ascii())
                && next.to_lowercase().eq(expected.to_lowercase())
        {
            continue;
        }
        return None;
    }

    let suffix = actual.as_str();
    let at_boundary = suffix.chars().next().is_none_or(|ch| {
        is_path_separator(ch) || ch.is_whitespace() || matches!(ch, '"' | '\'' | ')' | ']' | '}')
    });
    at_boundary.then_some(suffix)
}

fn sanitize_text(input: &str, profile: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut copied = 0;
    for (colon, _) in input.match_indices(':') {
        let Some(start) = colon.checked_sub(1) else {
            continue;
        };
        if start < copied || !input.as_bytes()[start].is_ascii_alphabetic() {
            continue;
        }
        let after_drive = &input[colon + 1..];
        let Some(suffix) = after_profile_path(&input[start..], profile)
            .or_else(|| after_profile_path(after_drive, fallback))
        else {
            continue;
        };
        out.push_str(&input[copied..start]);
        out.push_str("<user-profile>");
        copied = input.len() - suffix.len();
    }
    out.push_str(&input[copied..]);
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Writes a standard uncompressed (Store) ZIP file containing `(name, bytes)` entries.
/// The text of a log or settings file whatever its encoding: UTF-16 by its
/// byte order mark (LE or BE), UTF-8 without its mark, and anything else as
/// UTF-8 with the bytes that are not UTF-8 replaced, so no file is left out of
/// the zip for its encoding. A UTF-16 file cut off after an odd byte ends
/// in U+FFFD for it.
pub(crate) fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], word: fn([u8; 2]) -> u16| {
        let words = rest.chunks_exact(2).map(|c| word([c[0], c[1]]));
        let mut text: String = char::decode_utf16(words)
            .map(|c| c.unwrap_or('\u{FFFD}'))
            .collect();
        if !rest.len().is_multiple_of(2) {
            text.push('\u{FFFD}');
        }
        text
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn is_report_entry(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return false;
        }
    }
    !metadata.is_symlink()
}

fn is_report_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir() && is_report_entry(&metadata))
}

fn read_report_file(path: &Path) -> Option<Vec<u8>> {
    let metadata = fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() || !is_report_entry(&metadata) {
        return None;
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let mut file = options.open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || !is_report_entry(&metadata) {
        return None;
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Adds the file at `path`, decoded ([`decode_text`]) and redacted
/// ([`sanitize_text`]), to `entries` as `zip_name`; a file that cannot be
/// read is left out.
fn add_text_file(
    entries: &mut Vec<(String, Vec<u8>)>,
    zip_name: String,
    path: &Path,
    profile: &str,
    fallback: &str,
) {
    if let Some(bytes) = read_report_file(path) {
        let clean = sanitize_text(&decode_text(&bytes), profile, fallback);
        entries.push((zip_name, clean.into_bytes()));
    }
}

fn write_zip(mut f: impl Write, entries: &[(String, Vec<u8>)]) -> Result<()> {
    let mut central = Vec::new();
    let mut offset = 0u32;

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32(data);
        let size = data.len() as u32;

        // Local file header
        let mut local = Vec::with_capacity(30 + name_bytes.len());
        local.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        local.extend_from_slice(&20u16.to_le_bytes()); // version needed
        local.extend_from_slice(&0u16.to_le_bytes()); // flags
        local.extend_from_slice(&0u16.to_le_bytes()); // method = Store
        local.extend_from_slice(&0u16.to_le_bytes()); // mod time
        local.extend_from_slice(&0u16.to_le_bytes()); // mod date
        local.extend_from_slice(&crc.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        local.extend_from_slice(&0u16.to_le_bytes()); // extra len
        local.extend_from_slice(name_bytes);

        f.write_all(&local)?;
        f.write_all(data)?;

        // Central directory header
        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&0u16.to_le_bytes()); // method = Store
        central.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central.extend_from_slice(&0u16.to_le_bytes()); // mod date
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);

        offset = offset.wrapping_add((local.len() + data.len()) as u32);
    }

    let cd_offset = offset;
    let cd_size = central.len() as u32;
    f.write_all(&central)?;

    // End of central directory record
    let count = entries.len() as u16;
    f.write_all(&0x0605_4B50u32.to_le_bytes())?;
    f.write_all(&0u16.to_le_bytes())?;
    f.write_all(&0u16.to_le_bytes())?;
    f.write_all(&count.to_le_bytes())?;
    f.write_all(&count.to_le_bytes())?;
    f.write_all(&cd_size.to_le_bytes())?;
    f.write_all(&cd_offset.to_le_bytes())?;
    f.write_all(&0u16.to_le_bytes())?;
    Ok(())
}

fn write_report(out_dir: &Path, stamp: u64, entries: &[(String, Vec<u8>)]) -> Result<PathBuf> {
    let mut suffix = 0u64;
    loop {
        let name = if suffix == 0 {
            format!("larp-logs-{stamp}.zip")
        } else {
            format!("larp-logs-{stamp}-{suffix}.zip")
        };
        let path = out_dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => {
                write_zip(file, entries).with_context(|| format!("writing {}", path.display()))?;
                return Ok(path);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => suffix += 1,
            Err(error) => return Err(error).with_context(|| format!("creating {}", path.display())),
        }
    }
}

pub fn run() -> Result<()> {
    let exe = std::env::current_exe().context("locating larp.exe")?;
    let bin_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let root = bin_dir.parent().unwrap_or(bin_dir);

    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    // Which build packed the zip, first so a report cannot be read without
    // one (the same version the `--version` line prints).
    entries.push((
        "version.txt".to_owned(),
        format!("larp {}\n", option_env!("LARP_VERSION").unwrap_or("source")).into_bytes(),
    ));
    let profile = std::env::var("USERPROFILE").unwrap_or_default();
    let profile = profile.trim_end_matches(is_path_separator);
    let user = std::env::var("USERNAME").unwrap_or_default();
    let fallback = if user.is_empty() {
        String::new()
    } else {
        format!(r"\Users\{user}")
    };
    let mut add_file = |zip_name: String, path: &Path| {
        add_text_file(&mut entries, zip_name, path, profile, &fallback)
    };

    // 1. Logs beside larp, including stderr left by an interrupted launcher.
    for (dir, stderr_name) in [
        (root.join("logs"), "logs/play.log.err"),
        (bin_dir.join("logs"), "bin/logs/play.log.err"),
    ] {
        if is_report_directory(&dir)
            && let Ok(rd) = fs::read_dir(&dir)
        {
            add_file(stderr_name.to_owned(), &dir.join("play.log.err"));
            for ent in rd.flatten() {
                let p = ent.path();
                if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("log")) {
                    if let Some(name) = p.file_name().map(|n| n.to_string_lossy().into_owned()) {
                        add_file(format!("logs/{name}"), &p);
                    }
                }
            }
        }
    }

    // 2. Runtime options and both supported binding files.
    for name in ["options.ini", "controls.ini", "bindings.ini"] {
        let p = root.join(name);
        add_file(name.to_owned(), &p);
    }

    // 3. data\*\crashes.log & settings.ini
    let data_dir = std::env::var_os("LARP_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("data"));
    if is_report_directory(&data_dir)
        && let Ok(rd) = fs::read_dir(&data_dir)
    {
        for ent in rd.flatten() {
            let sub = ent.path();
            if is_report_directory(&sub) {
                let title_id = sub.file_name().unwrap_or_default().to_string_lossy();
                for fname in ["crashes.log", "settings.ini"] {
                    let p = sub.join(fname);
                    add_file(format!("data/{title_id}/{fname}"), &p);
                }
            }
        }
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let out_dir = if is_report_directory(&root.join("logs")) {
        root.join("logs")
    } else {
        root.to_path_buf()
    };
    let zip_path = write_report(&out_dir, stamp, &entries)?;

    for (name, _) in &entries {
        println!("in the zip: {name}");
    }
    if entries.is_empty() {
        println!("No log files found yet.");
    }
    let kb = fs::metadata(&zip_path)
        .map_or(0, |m| m.len())
        .div_ceil(1024);
    println!(
        "Logs zipped ({kb} KB, Windows profile paths redacted): {}",
        zip_path.display()
    );
    Ok(())
}

#[cfg(test)]
mod report_tests {
    use super::{SystemTime, UNIX_EPOCH, fs, write_report};

    #[test]
    fn reports_with_the_same_timestamp_keep_both_archives() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("larp-reports-{}-{nonce}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let first = write_report(&dir, 42, &[("play.log".into(), b"first".to_vec())]).unwrap();
        let first_bytes = fs::read(&first).unwrap();
        let second = write_report(&dir, 42, &[("play.log".into(), b"second".to_vec())]).unwrap();
        let saved_first = fs::read(&first).unwrap();
        let saved_second = fs::read(&second).unwrap();
        fs::remove_file(&first).unwrap();
        if first != second {
            fs::remove_file(&second).unwrap();
        }
        fs::remove_dir(&dir).unwrap();

        assert_eq!(first, dir.join("larp-logs-42.zip"));
        assert_eq!(second, dir.join("larp-logs-42-1.zip"));
        assert_eq!(saved_first, first_bytes);
        assert_ne!(saved_second, first_bytes);
    }
}

#[cfg(test)]
mod encoding_tests {
    use super::{add_text_file, decode_text, sanitize_text};

    /// A play.log written as UTF-16 LE (with its byte order mark) goes into
    /// the zip, decoded, with the profile path in it redacted. It was left
    /// out before: `fs::read_to_string` refused it and nothing said so.
    #[test]
    fn a_utf16_play_log_is_included_and_redacted() {
        let text = r"INFO mods: C:\Users\Example\Larp\bin\larp.exe".to_owned()
            + "\r\nERROR device removed\r\n";
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        let dir = std::env::temp_dir().join(format!("larp-ziplogs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let path = dir.join("play.log");
        std::fs::write(&path, &bytes).expect("the log written");
        let mut entries = Vec::new();
        add_text_file(
            &mut entries,
            "logs/play.log".to_owned(),
            &path,
            r"C:\Users\Example",
            r"\Users\Example",
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(entries.len(), 1, "the log is in the zip");
        let got = String::from_utf8(entries[0].1.clone()).expect("UTF-8 in the zip");
        assert_eq!(
            got,
            r"INFO mods: <user-profile>\Larp\bin\larp.exe".to_owned()
                + "\r\nERROR device removed\r\n"
        );
    }

    #[test]
    fn redacts_windows_profile_paths_at_component_boundaries() {
        let input = r#"Opened "d:/Profiles/ÉXAMPLE" and E:\uSeRs\X\play.log; kept E:\Users\X-other\play.log"#;
        let result = sanitize_text(input, r"D:\Profiles\éxample", r"\Users\x");
        assert_eq!(
            result,
            r#"Opened "<user-profile>" and <user-profile>\play.log; kept E:\Users\X-other\play.log"#
        );
        assert_eq!(sanitize_text(input, "", ""), input);
    }

    #[test]
    fn every_encoding_decodes() {
        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain("é ok".encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(decode_text(&be), "é ok", "UTF-16 BE");
        // Cut off after an odd byte, and a lone surrogate: each a U+FFFD.
        assert_eq!(
            decode_text(&[0xFF, 0xFE, b'o', 0, b'k', 0, b'!']),
            "ok\u{FFFD}"
        );
        assert_eq!(decode_text(&[0xFF, 0xFE, 0x00, 0xD8, b'a', 0]), "\u{FFFD}a");
        assert_eq!(
            decode_text(b"\xEF\xBB\xBFkey = 1"),
            "key = 1",
            "UTF-8 without its mark"
        );
        assert_eq!(decode_text("plain é".as_bytes()), "plain é");
        // A code-page byte (0xE9, é in Windows-1252) is replaced, the rest kept.
        assert_eq!(
            decode_text(b"caf\xE9 crash at +0x19f4f58"),
            "caf\u{FFFD} crash at +0x19f4f58"
        );
    }
}
