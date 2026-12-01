//! Deciding what character set a file's lyrics are in.
//!
//! Copied from KaraokeMachine's `km-song` (`encoding.rs`), without its text-file and UltraStar
//! readers. Karaoke MIDI files carry no encoding declaration, and real ones are routinely
//! Shift-JIS, CP949, CP874, GB18030, Windows-1251 or Windows-1252. Guessing per event gives
//! inconsistent results within one song, so the decision is made **once per file** from every
//! text byte it contains, then applied uniformly.
//!
//! The screen's font may not draw every script decoded here; decoding them correctly is nearly
//! free, and a font that does draw them shows them right.

use encoding_rs::{
    EUC_KR, Encoding, ISO_8859_2, ISO_8859_4, ISO_8859_13, SHIFT_JIS, UTF_8, WINDOWS_1250,
    WINDOWS_1252, WINDOWS_1254, WINDOWS_1257,
};

/// Whether an encoding label names something that can actually be decoded with.
///
/// **This exists so packaging can refuse what playback has to tolerate**, and the asymmetry is
/// deliberate. [`TextDecoder::resolve`] falls through to ordinary detection when a declared label
/// is unrecognised — it must, because refusing to play a song over a manifest typo would be the
/// worse failure. But that leniency meant, in KaraokeMachine, that a packager who wrote `cp-1252`
/// got detection's guess silently: the symptom was mojibake on exactly the songs the field had
/// been set to fix. So `pm_pkg::Manifest::problems` asks this.
///
/// The whole label vocabulary is the WHATWG Encoding Standard's, which is what `encoding_rs`
/// implements — so `windows-1252`, `cp1252` and `Windows-1252` are all the same known label, and
/// `cp-1252` is not a label at all.
#[must_use]
pub fn is_known_encoding(label: &str) -> bool {
    Encoding::for_label(label.as_bytes()).is_some()
}

/// A language whose words, in a legacy 8-bit file, are in a Latin-script encoding other than
/// Windows-1252: its BCP 47 primary subtag, the top-level domain `chardetng` takes as the hint,
/// and the encodings a guess hinted so may be.
///
/// **This is how a song's language eases what [`reads_as_another_script`] refuses.** KaraokeMachine
/// hands `chardetng` the domain of the language a file names (`ultrastar.rs`, `language_domain`):
/// on a short file a few accented letters read as well in windows-1250 as in windows-1252, and the
/// domain says which. PianoMachine never takes a Latin guess unhinted, since a loose file names no
/// language and its corpus is mostly Portuguese and Spanish, which `chardetng` misreads as
/// windows-1250; a package song that names one of these languages is the case where such a guess
/// is right, so there it stands, and only an encoding of that language's: a Polish song hinted to
/// `pl` that still comes out windows-1257 is not taken.
///
/// KaraokeMachine's list names languages by their English and native names; a manifest's
/// `language` is a BCP 47 tag, so here they are subtags, and Romanian, Slovene, Bosnian, Latvian,
/// Lithuanian and Estonian are added, whose legacy encodings `chardetng` also knows.
const LATIN_LANGUAGES: &[(&str, &[u8], &[&Encoding])] = &[
    ("pl", b"pl", CENTRAL),
    ("cs", b"cz", CENTRAL),
    ("sk", b"sk", CENTRAL),
    ("hu", b"hu", CENTRAL),
    ("hr", b"hr", CENTRAL),
    ("sl", b"si", CENTRAL),
    ("bs", b"ba", CENTRAL),
    ("ro", b"ro", CENTRAL),
    ("tr", b"tr", TURKISH),
    ("lt", b"lt", BALTIC),
    ("lv", b"lv", BALTIC),
    ("et", b"ee", BALTIC),
];

/// Central European: Windows-1250 and ISO-8859-2.
const CENTRAL: &[&Encoding] = &[WINDOWS_1250, ISO_8859_2];
/// Turkish: Windows-1254 (ISO-8859-9 is the same letters, and `encoding_rs` reads it as 1254).
const TURKISH: &[&Encoding] = &[WINDOWS_1254];
/// Baltic: Windows-1257, ISO-8859-13 and ISO-8859-4.
const BALTIC: &[&Encoding] = &[WINDOWS_1257, ISO_8859_13, ISO_8859_4];

/// The domain hint for `language`, a BCP 47 tag such as `pl` or `cs-CZ`, and the Latin encodings
/// a guess for it may be; `None` for a language whose legacy files are Windows-1252, or whose
/// script [`reads_as_another_script`] already recognises.
fn latin_language(language: &str) -> Option<(&'static [u8], &'static [&'static Encoding])> {
    let primary = language.split(['-', '_']).next()?.trim();
    LATIN_LANGUAGES
        .iter()
        .find(|(subtag, _, _)| primary.eq_ignore_ascii_case(subtag))
        .map(|&(_, domain, encodings)| (domain, encodings))
}

/// Whether `guess` decodes `bytes` into the letters of a script other than Latin.
///
/// **A guess is taken only when it changes the script, and this is PianoMachine's, not
/// KaraokeMachine's.** Over 20,000 files of a real corpus, mostly Portuguese, Spanish and English,
/// `chardetng` without a hint read 223 Portuguese files as windows-1250, turning `você` and `não`
/// into `vocę` and `năo`, and Spanish `¡¡¡` as GBK punctuation; it read two Chinese files right.
/// KaraokeMachine eases the first with the song's language as a hint, which a loose file does not
/// have. So a guess stands only where its text is mostly letters, and mostly letters outside the
/// Latin blocks: Cyrillic, Greek, Hebrew, Arabic, Thai, Japanese, Chinese, Korean. A Latin-script
/// 8-bit encoding other than Windows-1252 (Central European, Turkish, Baltic) is guessed only for
/// a song whose language says it ([`LATIN_LANGUAGES`]); otherwise a package declares it.
fn reads_as_another_script(guess: &'static Encoding, bytes: &[u8]) -> bool {
    if guess == WINDOWS_1252 {
        return false;
    }
    let (text, _, _) = guess.decode(bytes);
    let (mut letters, mut latin, mut other) = (0usize, 0usize, 0usize);
    for ch in text.chars().filter(|c| !c.is_ascii()) {
        if ch.is_alphabetic() {
            letters += 1;
            // Latin-1, Latin Extended-A and -B, IPA, and Latin Extended Additional.
            if u32::from(ch) < 0x370 || (0x1E00..0x1F00).contains(&u32::from(ch)) {
                latin += 1;
            }
        } else {
            other += 1;
        }
    }
    // A double-byte guess has been through `chardetng`'s check of every pair; a single-byte one
    // matches anything, so it needs more letters to stand on.
    let enough = !guess.is_single_byte() || letters - latin >= MIN_SCRIPT_LETTERS;
    enough && letters > other && latin * 2 < letters
}

/// Whether the bytes past ASCII are pairs from KS X 1001, EUC-KR proper (both bytes `0xA1` or
/// above), all but one in [`EUC_KR_TOLERANCE`].
///
/// `encoding_rs`'s EUC-KR is Windows-949, which also pairs a high byte with an ASCII letter, so
/// `´s` and `’t` in an English file written in Windows-1252 decode as Hangul. Korean karaoke files
/// are EUC-KR proper, give or take a stray byte in a track name.
fn mostly_strict_euc_kr(bytes: &[u8]) -> bool {
    let (mut pairs, mut broken) = (0usize, 0usize);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] < 0x80 {
            i += 1;
            continue;
        }
        match bytes.get(i + 1) {
            Some(&trail) if bytes[i] >= 0xA1 && trail >= 0xA1 => {
                pairs += 1;
                i += 2;
            }
            _ => {
                broken += 1;
                i += 1;
            }
        }
    }
    pairs > 0 && broken * EUC_KR_TOLERANCE <= pairs
}

/// One broken pair in this many is let pass by [`mostly_strict_euc_kr`].
const EUC_KR_TOLERANCE: usize = 50;

/// The fewest letters of another script that a single-byte guess in [`reads_as_another_script`],
/// and [`korean_or_japanese`], take as evidence: one `°` read as a Cyrillic `А` is not a Russian
/// song.
const MIN_SCRIPT_LETTERS: usize = 8;

/// The double-byte encoding `bytes` are written in, where they read as Korean or Japanese without
/// a single malformed sequence.
///
/// **PianoMachine's, because `chardetng` misses Korean karaoke files.** Their lyric events hold
/// one syllable each, two bytes and a space, and over 120,000 files of a real corpus it read 548
/// such files as windows-1251, Korean drawn as Cyrillic nonsense (KaraokeMachine reads them the
/// same way). Text in an 8-bit encoding almost never decodes as EUC-KR or Shift-JIS without an
/// error, since a lone accented letter beside a space is a broken pair, so a whole file that does
/// (for EUC-KR, but for a stray byte), and decodes mostly to Hangul or kana, is that.
///
/// A few letters are not enough: Spanish `¡¡¡B` is a valid pair and a Hangul syllable in the
/// Windows-949 extension of EUC-KR, so a file needs [`MIN_SCRIPT_LETTERS`] of them, and more letters
/// than other characters.
fn korean_or_japanese(bytes: &[u8]) -> Option<&'static Encoding> {
    let candidates: [(&'static Encoding, std::ops::RangeInclusive<u32>); 2] = [
        (EUC_KR, 0xAC00..=0xD7AF),    // Hangul syllables
        (SHIFT_JIS, 0x3040..=0x30FF), // Hiragana, Katakana
    ];
    for (encoding, script) in candidates {
        let text = if encoding == EUC_KR {
            if !mostly_strict_euc_kr(bytes) {
                continue;
            }
            encoding.decode_without_bom_handling(bytes).0
        } else {
            let Some(text) = encoding.decode_without_bom_handling_and_without_replacement(bytes)
            else {
                continue;
            };
            text
        };
        let (mut letters, mut in_script, mut other) = (0usize, 0usize, 0usize);
        for ch in text.chars().filter(|c| !c.is_ascii()) {
            if ch.is_alphabetic() {
                letters += 1;
                in_script += usize::from(script.contains(&u32::from(ch)));
            } else {
                other += 1;
            }
        }
        if in_script >= MIN_SCRIPT_LETTERS && letters > other && in_script * 2 > letters {
            return Some(encoding);
        }
    }
    None
}

/// A decided encoding, applied to every text event in one file.
#[derive(Debug, Clone, Copy)]
pub(super) struct TextDecoder {
    encoding: &'static Encoding,
}

impl TextDecoder {
    /// Resolves the encoding for a file.
    ///
    /// `samples` should be every text payload in the file — the more bytes, the better detection
    /// behaves. `declared` is an encoding label (as in `Shift_JIS`, `windows-1251`, `windows-949`)
    /// from the package manifest, and takes precedence when it names a known encoding. `language`
    /// is the song's language from the manifest, a BCP 47 tag, which may let a Latin-script guess
    /// stand ([`LATIN_LANGUAGES`]).
    ///
    /// **The label vocabulary is the WHATWG Encoding Standard's, not the platform's codepage
    /// names**, and the difference bites: `cp1252` is a label and `cp-1252` is not, `windows-949`
    /// and `euc-kr` are labels and `cp949` is not one at all. An unrecognised label falls through
    /// to detection here, deliberately; see [`is_known_encoding`].
    pub(super) fn resolve(
        samples: &[&[u8]],
        declared: Option<&str>,
        language: Option<&str>,
    ) -> Self {
        if let Some(label) = declared
            && let Some(encoding) = Encoding::for_label(label.as_bytes())
        {
            return Self { encoding };
        }

        let total: usize = samples.iter().map(|s| s.len()).sum();
        let mut joined = Vec::with_capacity(total);
        for sample in samples {
            joined.extend_from_slice(sample);
        }

        // Pure ASCII is valid in every encoding we would consider, so calling it UTF-8 is both
        // correct and stable -- detection on ASCII-only input is a coin flip worth avoiding.
        if std::str::from_utf8(&joined).is_ok() {
            return Self { encoding: UTF_8 };
        }

        // ISO-2022-JP is allowed: these are local files, not web content that could run scripts,
        // and it is a real encoding for Japanese karaoke files. UTF-8 is denied because the check
        // above already ruled it out, so letting the detector guess it would only produce mojibake.
        // `chardetng` answers windows-1252 when it has nothing better, which is what this module
        // decoded every non-UTF-8 file as before it.
        let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Allow);
        detector.feed(&joined, true);
        let hint = language.and_then(latin_language);
        let guess = detector.guess(
            hint.map(|(domain, _)| domain),
            chardetng::Utf8Detection::Deny,
        );
        let expected = hint.is_some_and(|(_, encodings)| encodings.contains(&guess));
        let encoding = if expected || reads_as_another_script(guess, &joined) {
            guess
        } else {
            WINDOWS_1252
        };
        if encoding.is_single_byte()
            && let Some(cjk) = korean_or_japanese(&joined)
        {
            return Self { encoding: cjk };
        }
        Self { encoding }
    }

    /// The encoding's canonical name.
    #[cfg(test)]
    fn name(&self) -> &'static str {
        self.encoding.name()
    }

    /// Decodes one payload, replacing malformed sequences rather than failing.
    ///
    /// A lyric that renders imperfectly is far better than a song that refuses to load.
    pub(super) fn decode(&self, bytes: &[u8]) -> String {
        let (text, _, _) = self.encoding.decode(bytes);
        text.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_is_treated_as_utf8_without_detection() {
        let decoder = TextDecoder::resolve(&[b"Hello ", b"world"], None, None);
        assert_eq!(decoder.name(), "UTF-8");
        assert_eq!(decoder.decode(b"Hello"), "Hello");
    }

    #[test]
    fn a_declared_encoding_wins_even_when_the_bytes_look_like_something_else() {
        // Valid UTF-8 bytes, but the manifest says CP1252, so they decode as CP1252 would.
        let bytes = "cção".as_bytes();
        let decoder = TextDecoder::resolve(&[bytes], Some("windows-1252"), None);
        assert_eq!(decoder.name(), "windows-1252");
        assert_ne!(decoder.decode(bytes), "cção");
    }

    #[test]
    fn an_unknown_declared_label_falls_through_to_the_normal_order() {
        let decoder = TextDecoder::resolve(&[b"plain"], Some("not-an-encoding"), None);
        assert_eq!(decoder.name(), "UTF-8");
    }

    /// The label vocabulary is the standard's, and the near misses are the point.
    #[test]
    fn a_platform_codepage_name_is_not_always_a_standard_label() {
        for known in [
            "windows-1252",
            "cp1252",
            "Windows-1252",
            "Shift_JIS",
            "euc-kr",
            "windows-949",
            "windows-1251",
        ] {
            assert!(is_known_encoding(known), "{known} should be a known label");
        }
        for unknown in ["cp-1252", "cp949", "Shift-JIS-2004", "not-an-encoding", ""] {
            assert!(
                !is_known_encoding(unknown),
                "{unknown} should not be a label"
            );
        }
    }

    #[test]
    fn malformed_bytes_are_replaced_rather_than_failing() {
        let decoder = TextDecoder::resolve(&[], Some("utf-8"), None);
        let decoded = decoder.decode(&[b'a', 0xFF, b'b']);
        assert!(decoded.starts_with('a') && decoded.ends_with('b'));
    }

    // The bytes below are written out rather than produced by encoding them, so what is tested is
    // the decision and not a round trip through `encoding_rs`.

    /// `これは にほんご の もじ を よむ ため の みじかい ぶんしょう です`, in Shift-JIS, split the way a
    /// file's lyric events are.
    const JAPANESE_SHIFT_JIS: [&[u8]; 3] = [
        &[0x82, 0xb1, 0x82, 0xea, 0x82, 0xcd, 0x20],
        &[
            0x82, 0xc9, 0x82, 0xd9, 0x82, 0xf1, 0x82, 0xb2, 0x20, 0x82, 0xcc, 0x20, 0x82, 0xe0,
            0x82, 0xb6, 0x20, 0x82, 0xf0, 0x20, 0x82, 0xe6, 0x82, 0xde, 0x20,
        ],
        &[
            0x82, 0xbd, 0x82, 0xdf, 0x20, 0x82, 0xcc, 0x20, 0x82, 0xdd, 0x82, 0xb6, 0x82, 0xa9,
            0x82, 0xa2, 0x20, 0x82, 0xd4, 0x82, 0xf1, 0x82, 0xb5, 0x82, 0xe5, 0x82, 0xa4, 0x20,
            0x82, 0xc5, 0x82, 0xb7,
        ],
    ];

    /// `Ой, то не вечер, то не вечер`, in Windows-1251.
    const RUSSIAN_WINDOWS_1251: [&[u8]; 2] = [
        &[0xce, 0xe9, 0x2c, 0x20, 0xf2, 0xee, 0x20, 0xed, 0xe5, 0x20],
        &[
            0xe2, 0xe5, 0xf7, 0xe5, 0xf0, 0x2c, 0x20, 0xf2, 0xee, 0x20, 0xed, 0xe5, 0x20, 0xe2,
            0xe5, 0xf7, 0xe5, 0xf0,
        ],
    ];

    fn decode_all(decoder: &TextDecoder, samples: &[&[u8]]) -> String {
        samples.iter().map(|s| decoder.decode(s)).collect()
    }

    #[test]
    fn japanese_lyrics_are_detected_as_shift_jis() {
        // ASCII track names beside them must not drown the lyrics that carry the evidence.
        let mut samples: Vec<&[u8]> = vec![b"Soft Karaoke", b"Words", b"Melody", b"Bass"];
        samples.extend_from_slice(&JAPANESE_SHIFT_JIS);
        let decoder = TextDecoder::resolve(&samples, None, None);
        assert_eq!(decoder.name(), "Shift_JIS");
        assert_eq!(
            decode_all(&decoder, &JAPANESE_SHIFT_JIS),
            "これは にほんご の もじ を よむ ため の みじかい ぶんしょう です"
        );
    }

    #[test]
    fn cyrillic_lyrics_are_detected_as_windows_1251() {
        let decoder = TextDecoder::resolve(&RUSSIAN_WINDOWS_1251, None, None);
        assert_eq!(decoder.name(), "windows-1251");
        assert_eq!(
            decode_all(&decoder, &RUSSIAN_WINDOWS_1251),
            "Ой, то не вечер, то не вечер"
        );
    }

    /// `간주 나 의 사 랑 그 대 여 내 가 너 를`, in EUC-KR, a syllable to an event as Korean karaoke
    /// files write it: the shape `chardetng` reads as windows-1251.
    const KOREAN_EUC_KR: [&[u8]; 6] = [
        &[0xb0, 0xa3, 0xc1, 0xd6, 0x20],
        &[0xb3, 0xaa, 0x20, 0xc0, 0xc7, 0x20],
        &[0xbb, 0xe7, 0x20, 0xb6, 0xfb, 0x20],
        &[0xb1, 0xd7, 0x20, 0xb4, 0xeb, 0x20, 0xbf, 0xa9, 0x20],
        &[0xb3, 0xbb, 0x20, 0xb0, 0xa1, 0x20],
        &[0xb3, 0xca, 0x20, 0xb8, 0xa6, 0x20],
    ];

    #[test]
    fn korean_lyrics_a_syllable_at_a_time_are_euc_kr() {
        let decoder = TextDecoder::resolve(&KOREAN_EUC_KR, None, None);
        assert_eq!(decoder.name(), "EUC-KR");
        assert_eq!(
            decode_all(&decoder, &KOREAN_EUC_KR),
            "간주 나 의 사 랑 그 대 여 내 가 너 를 "
        );
        // Cyrillic is not mistaken for it, nor is Latin-1.
        assert_eq!(
            TextDecoder::resolve(&RUSSIAN_WINDOWS_1251, None, None).name(),
            "windows-1251"
        );
    }

    #[test]
    fn latin_1_lyrics_are_still_windows_1252() {
        let samples: [&[u8]; 2] = [b"cora\xE7\xE3o ", b"n\xE3o se engana"];
        let decoder = TextDecoder::resolve(&samples, None, None);
        assert_eq!(decoder.name(), "windows-1252");
        // `você` and `não`, which `chardetng` reads as windows-1250 without a hint.
        let samples: [&[u8]; 3] = [b"Voc\xEA ", b"n\xE3o imagina ", b"a loucura de voc\xEA"];
        assert_eq!(
            TextDecoder::resolve(&samples, None, None).name(),
            "windows-1252"
        );
        // Spanish exclamations, which it can read as GBK punctuation.
        let samples: [&[u8]; 2] = [b"\xA1\xA1\xA1Boooomba!!! ", b"\xA1\xA1\xA1Seeexy!!!"];
        assert_eq!(
            TextDecoder::resolve(&samples, None, None).name(),
            "windows-1252"
        );
        // Curly and acute apostrophes, which Windows-949 pairs with the letter after them.
        let samples: [&[u8]; 4] = [
            b"Let\x92s do it again, don\x92t stop ",
            b"I don\xB4t believe you\xB4re not the truth ",
            b"she\x92s the greatest, it\x92s yours, there\x92s no ",
            b"won\xB4t you, couldn\xB4t help, I\xB4d like, you\xB4ll ",
        ];
        assert_eq!(
            TextDecoder::resolve(&samples, None, None).name(),
            "windows-1252"
        );
    }

    /// `příliš žluťoučký kůň úpěl ďábelské ódy`, in CP1250: a Latin script, so it is not guessed
    /// for a song that names no language, and a package declares it.
    #[test]
    fn central_european_lyrics_need_a_declared_encoding() {
        let czech: [&[u8]; 1] = [&[
            0x70, 0xf8, 0xed, 0x6c, 0x69, 0x9a, 0x20, 0x9e, 0x6c, 0x75, 0x9d, 0x6f, 0x75, 0xe8,
            0x6b, 0xfd, 0x20, 0x6b, 0xf9, 0xf2,
        ]];
        assert_eq!(
            TextDecoder::resolve(&czech, None, None).name(),
            "windows-1252"
        );
        let declared = TextDecoder::resolve(&czech, Some("windows-1250"), None);
        assert_eq!(declared.decode(czech[0]), "příliš žluťoučký kůň");
    }

    /// Each `(language, text)` pair below is written in the language's legacy encoding: Polish
    /// and Czech in CP1250, Turkish in CP1254, Lithuanian in CP1257. Unhinted they are all
    /// Windows-1252; hinted by the song's language each is read right.
    #[test]
    fn a_songs_language_lets_its_latin_encoding_be_guessed() {
        let cases: [(&str, &[u8], &str, &str); 4] = [
            (
                "pl",
                // `Gdzie strumyk płynie z wolna, rozsiewa zioła maj, stokrotka rosła polna`
                b"Gdzie strumyk p\xb3ynie z wolna, rozsiewa zio\xb3a maj, stokrotka ros\xb3a polna",
                "windows-1250",
                "Gdzie strumyk płynie z wolna, rozsiewa zioła maj, stokrotka rosła polna",
            ),
            (
                "cs-CZ",
                b"p\xf8\xedli\x9a \x9elu\x9dou\xe8k\xfd k\xf9\xf2 \xfap\xecl \xef\xe1belsk\xe9 \xf3dy",
                "windows-1250",
                "příliš žluťoučký kůň úpěl ďábelské ódy",
            ),
            (
                "tr",
                // `Ağlama değmez hayat bu gözyaşlarına, şarkı söyle`
                b"A\xf0lama de\xf0mez hayat bu g\xf6zya\xfelar\xfdna, \xfeark\xfd s\xf6yle",
                "windows-1254",
                "Ağlama değmez hayat bu gözyaşlarına, şarkı söyle",
            ),
            (
                "lt",
                // `Lietuva, tėvyne mūsų, tu didvyrių žeme, iš praeities tavo sūnūs`
                b"Lietuva, t\xebvyne m\xfbs\xf8, tu didvyri\xf8 \xfeeme, i\xf0 praeities tavo s\xfbn\xfbs",
                "windows-1257",
                "Lietuva, tėvyne mūsų, tu didvyrių žeme, iš praeities tavo sūnūs",
            ),
        ];
        for (language, bytes, encoding, text) in cases {
            let unhinted = TextDecoder::resolve(&[bytes], None, None);
            assert_eq!(unhinted.name(), "windows-1252", "{language} unhinted");
            let hinted = TextDecoder::resolve(&[bytes], None, Some(language));
            // `ł` is the same byte in windows-1250 and ISO-8859-2, and `chardetng` names the
            // latter for that line: either is right.
            let names = [encoding, "ISO-8859-2"];
            assert!(
                names.contains(&hinted.name()),
                "{language}: {}",
                hinted.name()
            );
            assert_eq!(hinted.decode(bytes), text);
        }
    }

    #[test]
    fn a_language_of_latin_1_keeps_windows_1252() {
        // `você` and `não` under `pt`, and under a language the list does not name.
        let samples: [&[u8]; 3] = [b"Voc\xEA ", b"n\xE3o imagina ", b"a loucura de voc\xEA"];
        for language in ["pt", "pt-BR", "es", "en", "xx", ""] {
            let decoder = TextDecoder::resolve(&samples, None, Some(language));
            assert_eq!(decoder.name(), "windows-1252", "{language}");
        }
        // A declared encoding still wins over the language.
        let declared = TextDecoder::resolve(&samples, Some("windows-1252"), Some("pl"));
        assert_eq!(declared.name(), "windows-1252");
        // And a language does not stop another script being recognised.
        let russian = TextDecoder::resolve(&RUSSIAN_WINDOWS_1251, None, Some("pl"));
        assert_eq!(russian.name(), "windows-1251");
    }

    #[test]
    fn a_declared_label_beats_a_positive_detection() {
        let decoder = TextDecoder::resolve(&JAPANESE_SHIFT_JIS, Some("windows-1252"), None);
        assert_eq!(decoder.name(), "windows-1252");
    }
}
