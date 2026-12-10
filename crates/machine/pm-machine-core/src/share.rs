//! A favorites folder, or one song's views, as a link to carry to another device in a QR code:
//! held up between two screens, read by the other device's camera, and opened in the app there.
//!
//! Shaped after KaraokeMachine's `km-remote-pages/src/share.rs` (and its sibling project's
//! `qrshare`): no network, no account and no pairing, a payload of decimal digits, and a check that
//! turns a damaged code away rather than importing part of it. **The payload is not theirs**,
//! because the songs are not named alike: a catalog there numbers its songs, so a folder is a list
//! of short numbers, while a song here is named by the SHA-256 of its MIDI file, 64 hex digits.
//!
//! # The link
//!
//! `pianomachine://f/<digits>` carries a folder and `pianomachine://v/<digits>` a song's views.
//! A link and not bare digits, because the device's own camera reads a QR code and offers to open
//! a link in the app whose scheme it is: the app needs no camera or scanner of its own. On iOS
//! SDL hands the opened link over as a dropped file whose name is the link ([`read_link`]).
//!
//! # The digits
//!
//! The payload is bytes written as decimal digits, seven bytes to seventeen digits: QR's numeric
//! mode spends 3⅓ bits a digit, so a byte costs 8.03 bits, where base64 in byte mode would cost
//! 10.7. The `qrcode` crate picks a mode per segment, so the link's few letters go in byte mode
//! and the digits in numeric mode on their own. Two check digits follow, the digits read as one
//! number modulo 97, as KaraokeMachine's do.
//!
//! # A folder
//!
//! `format(1) flags(1) name-length(1) name(UTF-8) count(2, big-endian) prefix×count(8 each)`.
//!
//! **A song is named by the first 8 bytes of its hash**, not all 32: a hash is random, so it
//! does not compress, and the whole one would hold a code to about 90 songs. Eight bytes find the
//! song among a device's songs as surely (two of a million songs share 64 bits with odds of about
//! one in 36 million), and keep a folder of 100 songs a comfortable code and about 350 the most
//! (`a_code_holds_about_three_hundred_and_fifty_songs`).
//! The cost: a song the receiving device lacks cannot be kept by its prefix to show once its
//! package arrives, as an imported file keeps it; it is counted and left out instead. A song
//! named otherwise than by a hash (a package without hashes, a loose folder's file) has nothing
//! another device could find it by, and is left out of the code.
//!
//! The flag says the folder is the first one, never renamed, as `backup`'s `first` does.
//!
//! # A song's views
//!
//! `format(1) hash(32) deflated views file`. **Compressed, as views are words and structure**:
//! a song's views file shrinks three to six times, so a song with a few views is a small code
//! where its file as it is would fill the largest QR code there is. The whole hash, as a views file
//! is kept by it whether the song is on this device or not.

use std::collections::HashMap;
use std::io::{Read, Write};

use pm_pkg::Catalog;

/// What every link starts with: the scheme the app is opened by.
pub const SCHEME: &str = "pianomachine://";

/// The kind of link carrying a favorites folder.
const FOLDER: &str = "f/";

/// The kind of link carrying a song's views.
const VIEWS: &str = "v/";

/// The payload shape this build writes and reads.
const FORMAT: u8 = 1;

/// How many bytes of a song's hash a folder names it by.
pub const PREFIX: usize = 8;

/// The most bytes a folder's name takes; a longer one is cut at a letter.
const MAX_NAME: usize = 255;

/// The most songs the count can say.
const MAX_SONGS: usize = u16::MAX as usize;

/// The folder flag marking the first folder.
const FIRST: u8 = 1;

/// How many digits each length of a block of bytes is written in, a block being seven bytes or
/// the shorter last one: the fewest that hold any value of that many bytes.
const DIGITS: [usize; 8] = [0, 3, 5, 8, 10, 13, 15, 17];

/// One favorites folder, as a code carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderCode {
    /// The folder's name on the device that showed the code.
    pub name: String,
    /// Whether it is the first folder there: it goes into the first folder here.
    pub first: bool,
    /// Its songs, by the first [`PREFIX`] bytes of their hashes, sorted and each once.
    pub songs: Vec<[u8; PREFIX]>,
}

/// One song's views, as a code carries them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewsCode {
    /// The song's hash, 64 lowercase hex digits: what its views are kept by.
    pub song: String,
    /// Its views file, as JSON.
    pub json: String,
}

/// What a link carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shared {
    /// A favorites folder.
    Folder(FolderCode),
    /// A song's views.
    Views(ViewsCode),
}

/// Why a link could not be made or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareError {
    /// A link of the app's, but not one this build can read: damaged, or of a later format.
    Damaged,
    /// Nothing to put in a code: no song of the folder can be named in one.
    Empty,
    /// More songs than a code can say.
    TooLarge,
}

/// A link carrying `folder`, the first folder when `first`, and how many of its songs were left
/// out for having no hash to be named by.
pub fn folder_link(
    name: &str,
    first: bool,
    keys: &[String],
) -> Result<(String, usize), ShareError> {
    let mut songs: Vec<[u8; PREFIX]> = keys.iter().filter_map(|key| prefix_of(key)).collect();
    let left_out = keys.len() - songs.len();
    songs.sort_unstable();
    songs.dedup();
    if songs.is_empty() {
        return Err(ShareError::Empty);
    }
    if songs.len() > MAX_SONGS {
        return Err(ShareError::TooLarge);
    }
    let name = cut(name.trim(), MAX_NAME);
    let mut bytes = Vec::with_capacity(5 + name.len() + songs.len() * PREFIX);
    bytes.push(FORMAT);
    bytes.push(if first { FIRST } else { 0 });
    bytes.push(name.len() as u8);
    bytes.extend_from_slice(name.as_bytes());
    bytes.extend_from_slice(&(songs.len() as u16).to_be_bytes());
    for song in &songs {
        bytes.extend_from_slice(song);
    }
    Ok((format!("{SCHEME}{FOLDER}{}", to_digits(&bytes)), left_out))
}

/// A link carrying the views of the song `song` (its hash), `json` being its views file.
pub fn views_link(song: &str, json: &str) -> Result<String, ShareError> {
    let hash = hash_bytes(song).ok_or(ShareError::Empty)?;
    let mut deflate = flate2::write::DeflateEncoder::new(
        Vec::with_capacity(json.len() / 3),
        flate2::Compression::best(),
    );
    let squeezed = deflate
        .write_all(json.as_bytes())
        .and_then(|()| deflate.finish())
        .map_err(|_| ShareError::Damaged)?;
    let mut bytes = Vec::with_capacity(1 + hash.len() + squeezed.len());
    bytes.push(FORMAT);
    bytes.extend_from_slice(&hash);
    bytes.extend_from_slice(&squeezed);
    Ok(format!("{SCHEME}{VIEWS}{}", to_digits(&bytes)))
}

/// What `link` carries; `None` when it is not a link of the app's at all, such as a file's path.
pub fn read_link(link: &str) -> Option<Result<Shared, ShareError>> {
    let rest = strip_scheme(link.trim())?;
    let (kind, digits) = if let Some(digits) = rest.strip_prefix(FOLDER) {
        (FOLDER, digits)
    } else if let Some(digits) = rest.strip_prefix(VIEWS) {
        (VIEWS, digits)
    } else {
        return Some(Err(ShareError::Damaged));
    };
    // A trailing slash, which some readers add to a link.
    let digits = digits.trim_end_matches('/');
    let Some(bytes) = from_digits(digits) else {
        return Some(Err(ShareError::Damaged));
    };
    let read = if kind == FOLDER {
        read_folder(&bytes).map(Shared::Folder)
    } else {
        read_views(&bytes).map(Shared::Views)
    };
    Some(read.ok_or(ShareError::Damaged))
}

/// The keys of the songs of `catalog` that `folder` names, and how many of its songs none of
/// them is.
pub fn find_songs(folder: &FolderCode, catalog: &Catalog) -> (Vec<String>, usize) {
    let mut by_prefix: HashMap<[u8; PREFIX], Vec<&str>> = HashMap::new();
    for song in &catalog.songs {
        if let Some(prefix) = prefix_of(&song.key) {
            by_prefix.entry(prefix).or_default().push(&song.key);
        }
    }
    let mut found = Vec::new();
    let mut missing = 0;
    for prefix in &folder.songs {
        match by_prefix.get(prefix) {
            // Two songs here sharing a prefix are both taken: a song too many in a folder is
            // easily taken out, a song lost is not seen to be.
            Some(keys) => found.extend(keys.iter().map(|key| (*key).to_owned())),
            None => missing += 1,
        }
    }
    // The prefixes are each once, so a key comes twice only if a catalog lists a song twice.
    found.sort_unstable();
    found.dedup();
    (found, missing)
}

/// `link` without the scheme, the scheme's letters in any case as URLs allow; `None` without it.
fn strip_scheme(link: &str) -> Option<&str> {
    let head = link.get(..SCHEME.len())?;
    head.eq_ignore_ascii_case(SCHEME)
        .then(|| &link[SCHEME.len()..])
}

/// The folder in `bytes`, or `None` when they are not one, whole.
fn read_folder(bytes: &[u8]) -> Option<FolderCode> {
    let (&format, rest) = bytes.split_first()?;
    if format != FORMAT {
        return None;
    }
    let (&flags, rest) = rest.split_first()?;
    let (&name_len, rest) = rest.split_first()?;
    let (name, rest) = rest.split_at_checked(usize::from(name_len))?;
    let (count, rest) = rest.split_at_checked(2)?;
    let count = usize::from(u16::from_be_bytes([count[0], count[1]]));
    if count == 0 || rest.len() != count * PREFIX {
        return None;
    }
    let songs = rest.as_chunks::<PREFIX>().0.to_vec();
    Some(FolderCode {
        // A name that is not UTF-8 is a label lost, not a folder lost: the songs are the point.
        name: String::from_utf8(name.to_vec()).unwrap_or_default(),
        first: flags & FIRST != 0,
        songs,
    })
}

/// The views in `bytes`, or `None` when they are not a song's views, whole.
fn read_views(bytes: &[u8]) -> Option<ViewsCode> {
    let (&format, rest) = bytes.split_first()?;
    if format != FORMAT {
        return None;
    }
    let (hash, squeezed) = rest.split_at_checked(32)?;
    let mut json = String::new();
    flate2::read::DeflateDecoder::new(squeezed)
        .read_to_string(&mut json)
        .ok()?;
    Some(ViewsCode {
        song: hash.iter().map(|b| format!("{b:02x}")).collect(),
        json,
    })
}

/// The hash a song's catalog key names it by, as 64 hex digits: a package's song is keyed
/// `sha256:` and the hex (its manifest's `content_hash`), and a views file is named by the hex
/// alone. `None` for a key that is no hash.
pub fn key_hash(key: &str) -> Option<&str> {
    let hex = key.strip_prefix("sha256:").unwrap_or(key);
    hash_bytes(hex).map(|_| hex)
}

/// The first [`PREFIX`] bytes of the hash `key` names, or `None` when it is no hash.
fn prefix_of(key: &str) -> Option<[u8; PREFIX]> {
    let hash = hash_bytes(key_hash(key)?)?;
    Some(
        hash[..PREFIX]
            .try_into()
            .expect("a hash is longer than a prefix"),
    )
}

/// The 32 bytes of the hash `key`, 64 hex digits; `None` when it is anything else.
fn hash_bytes(key: &str) -> Option<[u8; 32]> {
    if key.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(key.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
}

/// `text` cut to at most `max` bytes, at the start of a letter.
fn cut(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut at = max;
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    &text[..at]
}

/// `bytes` as decimal digits, seven bytes to seventeen digits, then two check digits.
fn to_digits(bytes: &[u8]) -> String {
    let mut digits = String::with_capacity(bytes.len() * 17 / 7 + 5);
    for block in bytes.chunks(7) {
        let value = block.iter().fold(0u64, |n, &b| (n << 8) | u64::from(b));
        digits.push_str(&format!("{value:0width$}", width = DIGITS[block.len()]));
    }
    let check = check(&digits);
    digits.push_str(&format!("{check:02}"));
    digits
}

/// The bytes `digits` write, or `None` when they are not digits [`to_digits`] wrote whole.
fn from_digits(digits: &str) -> Option<Vec<u8>> {
    if digits.len() < 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (body, given) = digits.split_at(digits.len() - 2);
    if given.parse::<u32>().ok()? != check(body) {
        return None;
    }
    let last = DIGITS.iter().position(|&d| d == body.len() % 17)?;
    let mut bytes = Vec::with_capacity(body.len() * 7 / 17 + 7);
    let mut at = 0;
    while at < body.len() {
        let (width, count) = if body.len() - at >= 17 {
            (17, 7)
        } else {
            (DIGITS[last], last)
        };
        let value: u64 = body[at..at + width].parse().ok()?;
        if count < 8 && value >> (8 * count) != 0 {
            return None;
        }
        bytes.extend((0..count).rev().map(|i| (value >> (8 * i)) as u8));
        at += width;
    }
    Some(bytes)
}

/// `digits` read as one number, modulo 97: a digit at a time, as the number is far too long for
/// any integer.
fn check(digits: &str) -> u32 {
    digits
        .bytes()
        .fold(0, |r, d| (r * 10 + u32::from(d - b'0')) % 97)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(n: u8) -> String {
        (0..32)
            .map(|i| format!("{:02x}", n.wrapping_mul(31).wrapping_add(i)))
            .collect()
    }

    #[test]
    fn bytes_go_to_digits_and_back_whatever_their_length() {
        for len in 0..40 {
            let bytes: Vec<u8> = (0..len)
                .map(|i| (i as u8).wrapping_mul(97) ^ 0xa5)
                .collect();
            let digits = to_digits(&bytes);
            assert!(digits.bytes().all(|b| b.is_ascii_digit()));
            assert_eq!(from_digits(&digits), Some(bytes), "{len} bytes");
        }
        let all_ones = to_digits(&[0xff; 7]);
        assert_eq!(
            &all_ones[..17],
            "72057594037927935",
            "the most seven bytes hold"
        );
    }

    #[test]
    fn a_digit_changed_or_lost_is_turned_away() {
        let digits = to_digits(b"a favorites folder");
        let mut changed = digits.clone().into_bytes();
        changed[5] = if changed[5] == b'9' {
            b'0'
        } else {
            changed[5] + 1
        };
        assert_eq!(from_digits(std::str::from_utf8(&changed).unwrap()), None);
        assert_eq!(from_digits(&digits[..digits.len() - 1]), None);
        assert_eq!(from_digits(&digits[1..]), None);
        assert_eq!(from_digits("12a4"), None);
    }

    #[test]
    fn a_folder_goes_through_a_link_by_its_songs_prefixes() {
        let keys = vec![hash(3), hash(1), "party#4".to_owned(), hash(3), hash(2)];
        let (link, left_out) = folder_link("  Músicas de Bach ", true, &keys).unwrap();
        assert_eq!(left_out, 1, "the key that is no hash");
        assert!(link.starts_with("pianomachine://f/"), "{link}");
        let Some(Ok(Shared::Folder(folder))) = read_link(&link) else {
            panic!("{link}");
        };
        assert_eq!(folder.name, "Músicas de Bach");
        assert!(folder.first);
        assert_eq!(folder.songs.len(), 3, "each song once");
        let mut wanted: Vec<_> = [hash(1), hash(2), hash(3)]
            .iter()
            .map(|k| prefix_of(k).unwrap())
            .collect();
        wanted.sort_unstable();
        assert_eq!(folder.songs, wanted);
    }

    #[test]
    fn a_folder_with_no_song_to_name_makes_no_link() {
        assert_eq!(
            folder_link("Loose", false, &["file:/songs/a.mid".to_owned()]),
            Err(ShareError::Empty)
        );
        assert_eq!(folder_link("None", false, &[]), Err(ShareError::Empty));
    }

    #[test]
    fn a_long_name_is_cut_at_a_letter() {
        let name = "ç".repeat(200);
        let (link, _) = folder_link(&name, false, &[hash(1)]).unwrap();
        let Some(Ok(Shared::Folder(folder))) = read_link(&link) else {
            panic!();
        };
        assert_eq!(folder.name, "ç".repeat(127));
    }

    #[test]
    fn a_hundred_songs_fit_in_under_two_thousand_digits() {
        let keys: Vec<String> = (0..100).map(hash).collect();
        let (link, _) = folder_link("To learn", false, &keys).unwrap();
        let digits = link.len() - SCHEME.len() - FOLDER.len();
        assert!((1900..2000).contains(&digits), "{digits}");
    }

    /// What a camera reads off the QR code of `link`, drawn four pixels a module.
    fn scanned(link: &str) -> String {
        let qr = pm_display::QrMatrix::encode_with_level(link, pm_display::EcLevel::L)
            .expect("the link fits a QR code");
        let (cell, quiet) = (4, 4);
        let side = (qr.size + 2 * quiet) * cell;
        let mut picture = rqrr::PreparedImage::prepare_from_greyscale(side, side, |x, y| {
            let (column, row) = (
                (x / cell).wrapping_sub(quiet),
                (y / cell).wrapping_sub(quiet),
            );
            if qr.is_dark(column, row) { 0 } else { 255 }
        });
        let grids = picture.detect_grids();
        assert_eq!(grids.len(), 1, "one code in the picture");
        grids[0].decode().expect("the code reads").1
    }

    #[test]
    fn a_folders_code_reads_back_off_the_screen() {
        let keys: Vec<String> = (0..100).map(hash).collect();
        let (link, _) = folder_link("Bach", false, &keys).unwrap();
        assert_eq!(scanned(&link), link);
    }

    #[test]
    fn a_songs_views_code_reads_back_off_the_screen() {
        let view = r#"{"name":"View 1","by_channel":false,"parts":[{"name":"Acoustic Grand Piano","channels":[2],"played":true,"muted":false,"solo":false,"lane":0},{"name":"Acoustic Bass","channels":[0],"played":true,"muted":false,"solo":false,"lane":2},{"name":"Drums","channels":[9],"played":false,"muted":false,"solo":false,"lane":0}],"drum_muted":[false,false,false]}"#;
        let json = format!(
            r#"{{"views_version":2,"title":"Hey Jude","views":[{view},{}]}}"#,
            view.replace("View 1", "Hands")
        );
        let link = views_link(&hash(5), &json).unwrap();
        assert_eq!(scanned(&link), link);
        let Some(Ok(Shared::Views(views))) = read_link(&scanned(&link)) else {
            panic!();
        };
        assert_eq!(views.json, json);
    }

    #[test]
    fn a_code_holds_about_three_hundred_and_fifty_songs() {
        let link = |songs: u16| {
            let keys: Vec<String> = (0..songs)
                .map(|n| {
                    format!(
                        "{:016x}{}",
                        u64::from(n).wrapping_mul(0x9e37_79b9_7f4a_7c15),
                        "0".repeat(48)
                    )
                })
                .collect();
            folder_link("A long folder name", false, &keys).unwrap().0
        };
        assert!(
            pm_display::QrMatrix::encode_with_level(&link(350), pm_display::EcLevel::L).is_some()
        );
        assert!(
            pm_display::QrMatrix::encode_with_level(&link(370), pm_display::EcLevel::L).is_none()
        );
    }

    #[test]
    fn a_songs_views_go_through_a_link_compressed() {
        let json = r#"{"views_version":2,"title":"Hey Jude","views":[{"name":"View 1","parts":[{"name":"Acoustic Grand Piano","channels":[2],"played":true,"muted":false,"solo":false},{"name":"Acoustic Bass","channels":[0],"played":true,"muted":false,"solo":false}]}]}"#;
        let link = views_link(&hash(7), json).unwrap();
        assert!(link.starts_with("pianomachine://v/"));
        let Some(Ok(Shared::Views(views))) = read_link(&link) else {
            panic!("{link}");
        };
        assert_eq!(views.song, hash(7));
        assert_eq!(views.json, json);
        assert_eq!(views_link("not a hash", json), Err(ShareError::Empty));
    }

    #[test]
    fn only_the_apps_links_are_read() {
        assert_eq!(read_link("/songs/party.pmpkg"), None);
        assert_eq!(read_link("file:///var/mobile/party.pmpkg"), None);
        assert_eq!(read_link("https://example.test/f/123"), None);
        assert_eq!(
            read_link("pianomachine://x/1234"),
            Some(Err(ShareError::Damaged))
        );
        assert_eq!(
            read_link("pianomachine://f/1234"),
            Some(Err(ShareError::Damaged))
        );
        let (link, _) = folder_link("A", false, &[hash(1)]).unwrap();
        let shouted = link.replacen("pianomachine://", "PianoMachine://", 1);
        assert!(matches!(
            read_link(&format!("{shouted}/")),
            Some(Ok(Shared::Folder(_)))
        ));
    }

    #[test]
    fn the_songs_are_found_by_their_prefixes_and_the_rest_counted() {
        // A package's songs are keyed `sha256:` and the hex, as its manifest's content hash.
        let packaged = |n| format!("sha256:{}", hash(n));
        let mut catalog = Catalog::default();
        for (i, key) in [packaged(1), packaged(2), "party#3".to_owned()]
            .into_iter()
            .enumerate()
        {
            let mut song = pm_pkg::CatalogSong::new(0, i as u32 + 1, &format!("Song {i}"), None);
            song.key = key;
            catalog.songs.push(song);
        }
        let keys = [packaged(1), packaged(2), packaged(9), "party#3".to_owned()];
        let (link, left_out) = folder_link("Mix", false, &keys).unwrap();
        assert_eq!(left_out, 1, "only the key that is no hash");
        let Some(Ok(Shared::Folder(folder))) = read_link(&link) else {
            panic!();
        };
        let (found, missing) = find_songs(&folder, &catalog);
        let mut wanted = [packaged(1), packaged(2)];
        wanted.sort();
        assert_eq!(found, wanted, "the keys as this catalog has them");
        assert_eq!(missing, 1);
    }

    #[test]
    fn a_keys_hash_is_the_hex_with_or_without_its_label() {
        assert_eq!(
            key_hash(&format!("sha256:{}", hash(4))),
            Some(hash(4).as_str())
        );
        assert_eq!(key_hash(&hash(4)), Some(hash(4).as_str()));
        assert_eq!(key_hash("party#3"), None);
        assert_eq!(key_hash("sha256:abc"), None);
    }
}
