//! The container a `.pmpkg` is: magic bytes, entries, a directory, a footer.
//!
//! Copied from KaraokeMachine's `.kmpkg` container, without its linked entries. It is deliberately
//! not a zip, so a file manager does not open a package as a folder and invite renaming a song or
//! deleting the manifest.
//!
//! ```text
//! 0                header: magic, container version, flags
//! 16               the entries, back to back
//!                  the directory: one record per entry
//!                  footer: where the directory is, and the closing magic
//! ```
//!
//! - **The directory is the only table**: an entry carries no header of its own.
//! - **The footer is a fixed size at a fixed end**, so opening is two seeks, and a file that lost its
//!   tail fails on the closing magic.
//! - Every offset and length is a little-endian `u64`.

use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom, Write};

use flate2::Compression;
use flate2::write::{DeflateDecoder, DeflateEncoder};

/// The first eight bytes of every package: the name, then `0x1a` so a terminal printing one stops.
const MAGIC: [u8; 8] = [b'P', b'M', b'P', b'K', b'G', 0x1a, 0x00, 0x00];

/// The container version this build reads and writes. Separate from the manifest's `format`, which
/// says what the songs are; this says how to find them.
const CONTAINER_VERSION: u16 = 1;

/// Magic, version, flags, and two zero bytes.
const HEADER_LEN: u64 = 16;

/// The last eight bytes of every package; distinct from [`MAGIC`] so half a file cannot pass.
const FOOTER_MAGIC: [u8; 8] = *b"PMPKGEND";

/// Directory offset, directory length, closing magic.
const FOOTER_LEN: u64 = 24;

/// The most of a directory this build will hold in memory. The directory is read before anything
/// has decided the package is real, so its length is only a claim.
const MAX_DIRECTORY_BYTES: u64 = 4 * 1024 * 1024;

/// What every deflated entry is compressed at; named so two builds of the same songs match.
const DEFLATE_LEVEL: Compression = Compression::new(6);

/// How an entry's bytes are held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    /// Written as they are.
    Stored,
    /// Deflated.
    Deflate,
}

impl Method {
    const fn code(self) -> u8 {
        match self {
            Self::Stored => 0,
            Self::Deflate => 1,
        }
    }

    const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Stored),
            1 => Some(Self::Deflate),
            _ => None,
        }
    }
}

/// One entry, as the directory records it.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    /// Its name, with forward slashes.
    name: String,
    method: Method,
    offset: u64,
    stored_len: u64,
    real_len: u64,
    crc: u32,
}

/// Why a container could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum ContainerError {
    /// The read or write itself failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// It does not begin the way a package does.
    #[error("it is not a PianoMachine package")]
    NotAPackage,
    /// It names a container this build does not read.
    #[error("it is in container version {0}; this PianoMachine reads version {CONTAINER_VERSION}")]
    UnsupportedContainer(u16),
    /// Its structure does not hold together.
    #[error("{0}")]
    Malformed(String),
    /// An entry expands past the limit asked for.
    #[error("{0} is larger than a package entry may be")]
    TooLarge(String),
}

/// An open container: the reader it came from, and every entry's byte range.
#[derive(Debug)]
pub(crate) struct Container<R> {
    reader: R,
    entries: BTreeMap<String, Entry>,
}

impl<R: Read + Seek> Container<R> {
    /// Reads a container's header, footer and directory, checking every entry lies before the
    /// directory, so a half-copied package fails here rather than in the middle of a song.
    pub(crate) fn open(mut reader: R) -> Result<Self, ContainerError> {
        let total = reader.seek(SeekFrom::End(0))?;
        if total < HEADER_LEN + FOOTER_LEN {
            return Err(ContainerError::NotAPackage);
        }

        reader.rewind()?;
        let mut header = [0_u8; HEADER_LEN as usize];
        reader.read_exact(&mut header)?;
        if header[..8] != MAGIC {
            return Err(ContainerError::NotAPackage);
        }
        let version = u16::from_le_bytes([header[8], header[9]]);
        if version != CONTAINER_VERSION {
            return Err(ContainerError::UnsupportedContainer(version));
        }

        reader.seek(SeekFrom::Start(total - FOOTER_LEN))?;
        let mut footer = [0_u8; FOOTER_LEN as usize];
        reader.read_exact(&mut footer)?;
        if footer[16..24] != FOOTER_MAGIC {
            return Err(malformed(
                "it does not end the way a package ends; it is truncated",
            ));
        }
        let directory_at = u64::from_le_bytes(footer[0..8].try_into().expect("eight bytes"));
        let directory_len = u64::from_le_bytes(footer[8..16].try_into().expect("eight bytes"));
        if directory_len > MAX_DIRECTORY_BYTES {
            return Err(ContainerError::Malformed(format!(
                "its directory claims {directory_len} bytes, past the {MAX_DIRECTORY_BYTES} this \
                 build will read"
            )));
        }
        let directory_end = directory_at
            .checked_add(directory_len)
            .ok_or_else(|| malformed("its directory overflows the file"))?;
        if directory_at < HEADER_LEN || directory_end != total - FOOTER_LEN {
            return Err(malformed(
                "its directory is not where its footer says it is",
            ));
        }

        reader.seek(SeekFrom::Start(directory_at))?;
        let mut directory = vec![0_u8; directory_len as usize];
        reader.read_exact(&mut directory)?;
        let entries = parse_directory(&directory, directory_at)?;
        Ok(Self { reader, entries })
    }

    /// One entry by name, read whole and checked against its CRC, refusing one that expands past
    /// `limit`. `None` when there is no such entry.
    pub(crate) fn read(
        &mut self,
        name: &str,
        limit: u64,
    ) -> Option<Result<Vec<u8>, ContainerError>> {
        let entry = self.entries.get(name)?.clone();
        Some(self.read_entry(&entry, limit))
    }

    fn read_entry(&mut self, entry: &Entry, limit: u64) -> Result<Vec<u8>, ContainerError> {
        if entry.real_len > limit {
            return Err(ContainerError::TooLarge(entry.name.clone()));
        }
        self.reader.seek(SeekFrom::Start(entry.offset))?;
        let mut ranged = (&mut self.reader).take(entry.stored_len);
        // The cap is on the bytes that arrive, not on the length claimed: deflate reaches roughly a
        // thousand to one.
        let mut sink = CappedSink {
            bytes: Vec::with_capacity(entry.real_len as usize),
            limit,
        };
        let copied = match entry.method {
            Method::Stored => std::io::copy(&mut ranged, &mut sink).map(|_| ()),
            Method::Deflate => {
                let mut decoder = DeflateDecoder::new(&mut sink);
                std::io::copy(&mut ranged, &mut decoder).and_then(|_| decoder.finish().map(|_| ()))
            }
        };
        match copied {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::WriteZero => {
                return Err(ContainerError::TooLarge(entry.name.clone()));
            }
            Err(error) => return Err(error.into()),
        }
        if sink.bytes.len() as u64 != entry.real_len || crc32fast::hash(&sink.bytes) != entry.crc {
            return Err(ContainerError::Malformed(format!(
                "{} is damaged: its bytes do not match the directory",
                entry.name
            )));
        }
        Ok(sink.bytes)
    }
}

fn malformed(what: &str) -> ContainerError {
    ContainerError::Malformed(what.to_owned())
}

/// A sink that refuses to grow past a ceiling, so an inflating read stops rather than allocating.
struct CappedSink {
    bytes: Vec<u8>,
    limit: u64,
}

impl Write for CappedSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len() as u64 + buf.len() as u64 > self.limit {
            return Err(std::io::Error::from(std::io::ErrorKind::WriteZero));
        }
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Reads the directory's records, checking each against where the entries have to end.
fn parse_directory(
    directory: &[u8],
    directory_at: u64,
) -> Result<BTreeMap<String, Entry>, ContainerError> {
    let take = |at: usize, len: usize| -> Result<&[u8], ContainerError> {
        directory
            .get(at..at + len)
            .ok_or_else(|| malformed("a directory record runs past the directory"))
    };
    let number = |at: &mut usize| -> Result<u64, ContainerError> {
        let n = u64::from_le_bytes(take(*at, 8)?.try_into().expect("eight bytes"));
        *at += 8;
        Ok(n)
    };
    let count = u32::from_le_bytes(take(0, 4)?.try_into().expect("four bytes"));
    let mut at = 4usize;
    let mut entries = BTreeMap::new();
    for _ in 0..count {
        let name_len = u16::from_le_bytes(take(at, 2)?.try_into().expect("two bytes")) as usize;
        at += 2;
        let name = std::str::from_utf8(take(at, name_len)?)
            .map_err(|_| malformed("a directory record names an entry that is not text"))?
            .to_owned();
        at += name_len;
        let method = Method::from_code(take(at, 1)?[0]).ok_or_else(|| {
            ContainerError::Malformed(format!("{name} is held in a way this build does not read"))
        })?;
        at += 1;
        let offset = number(&mut at)?;
        let stored_len = number(&mut at)?;
        let real_len = number(&mut at)?;
        let crc = u32::from_le_bytes(take(at, 4)?.try_into().expect("four bytes"));
        at += 4;

        let end = offset.checked_add(stored_len).ok_or_else(|| {
            ContainerError::Malformed(format!("{name} claims a length that overflows the package"))
        })?;
        if offset < HEADER_LEN || end > directory_at {
            return Err(ContainerError::Malformed(format!(
                "{name} ends at {end} and the package's entries end at {directory_at}; it is \
                 truncated"
            )));
        }
        if method == Method::Stored && stored_len != real_len {
            return Err(ContainerError::Malformed(format!(
                "{name} is stored and claims two different lengths"
            )));
        }
        let entry = Entry {
            name: name.clone(),
            method,
            offset,
            stored_len,
            real_len,
            crc,
        };
        if entries.insert(name.clone(), entry).is_some() {
            return Err(ContainerError::Malformed(format!(
                "{name} is in the directory twice"
            )));
        }
    }
    if at != directory.len() {
        return Err(malformed("its directory is longer than its records"));
    }
    Ok(entries)
}

/// Writes a container, entry by entry, in the order they are given.
pub(crate) struct Writer<W: Write> {
    writer: W,
    /// Where the next entry begins, which is also how much has been written.
    at: u64,
    entries: Vec<Entry>,
}

impl<W: Write> Writer<W> {
    /// Starts a package, writing its header.
    pub(crate) fn new(mut writer: W) -> Result<Self, ContainerError> {
        let mut header = [0_u8; HEADER_LEN as usize];
        header[..8].copy_from_slice(&MAGIC);
        header[8..10].copy_from_slice(&CONTAINER_VERSION.to_le_bytes());
        writer.write_all(&header)?;
        Ok(Self {
            writer,
            at: HEADER_LEN,
            entries: Vec::new(),
        })
    }

    /// Writes one entry from bytes in memory.
    pub(crate) fn write_entry(
        &mut self,
        name: &str,
        method: Method,
        bytes: &[u8],
    ) -> Result<(), ContainerError> {
        let mut counted = Counted {
            inner: &mut self.writer,
            count: 0,
        };
        match method {
            Method::Stored => counted.write_all(bytes)?,
            Method::Deflate => {
                let mut encoder = DeflateEncoder::new(&mut counted, DEFLATE_LEVEL);
                encoder.write_all(bytes)?;
                encoder.finish()?;
            }
        }
        let stored_len = counted.count;
        self.entries.push(Entry {
            name: name.to_owned(),
            method,
            offset: self.at,
            stored_len,
            real_len: bytes.len() as u64,
            crc: crc32fast::hash(bytes),
        });
        self.at += stored_len;
        Ok(())
    }

    /// Writes the directory and the footer, and gives back what was being written to.
    pub(crate) fn finish(mut self) -> Result<W, ContainerError> {
        let directory_at = self.at;
        let mut directory = Vec::with_capacity(64 * self.entries.len() + 4);
        let count = u32::try_from(self.entries.len())
            .map_err(|_| malformed("it holds more entries than a package can name"))?;
        directory.extend_from_slice(&count.to_le_bytes());
        for entry in &self.entries {
            let name_len = u16::try_from(entry.name.len()).map_err(|_| {
                ContainerError::Malformed(format!("{} is too long to name", entry.name))
            })?;
            directory.extend_from_slice(&name_len.to_le_bytes());
            directory.extend_from_slice(entry.name.as_bytes());
            directory.push(entry.method.code());
            directory.extend_from_slice(&entry.offset.to_le_bytes());
            directory.extend_from_slice(&entry.stored_len.to_le_bytes());
            directory.extend_from_slice(&entry.real_len.to_le_bytes());
            directory.extend_from_slice(&entry.crc.to_le_bytes());
        }
        self.writer.write_all(&directory)?;

        let mut footer = [0_u8; FOOTER_LEN as usize];
        footer[0..8].copy_from_slice(&directory_at.to_le_bytes());
        footer[8..16].copy_from_slice(&(directory.len() as u64).to_le_bytes());
        footer[16..24].copy_from_slice(&FOOTER_MAGIC);
        self.writer.write_all(&footer)?;
        self.writer.flush()?;
        Ok(self.writer)
    }
}

/// A writer that counts what passes through it.
struct Counted<'a, W: Write> {
    inner: &'a mut W,
    count: u64,
}

impl<W: Write> Write for Counted<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let written = self.inner.write(buf)?;
        self.count += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn package(entries: &[(&str, Method, &[u8])]) -> Vec<u8> {
        let mut writer = Writer::new(Vec::new()).unwrap();
        for (name, method, bytes) in entries {
            writer.write_entry(name, *method, bytes).unwrap();
        }
        writer.finish().unwrap()
    }

    #[test]
    fn entries_read_back_as_written() {
        let bytes = package(&[
            ("midi/1.mid", Method::Deflate, b"MThd and more"),
            ("raw", Method::Stored, b"plain"),
        ]);
        let mut container = Container::open(Cursor::new(bytes)).unwrap();
        assert_eq!(
            container.read("midi/1.mid", 1024).unwrap().unwrap(),
            b"MThd and more"
        );
        assert_eq!(container.read("raw", 1024).unwrap().unwrap(), b"plain");
        assert!(container.read("missing", 1024).is_none());
    }

    #[test]
    fn a_truncated_or_foreign_file_is_refused() {
        let bytes = package(&[("a", Method::Deflate, b"hello")]);
        let cut = bytes[..bytes.len() - 3].to_vec();
        assert!(matches!(
            Container::open(Cursor::new(cut)),
            Err(ContainerError::Malformed(_))
        ));
        assert!(matches!(
            Container::open(Cursor::new(vec![0_u8; 64])),
            Err(ContainerError::NotAPackage)
        ));
    }

    #[test]
    fn a_damaged_entry_or_one_past_the_limit_is_refused() {
        let mut bytes = package(&[("a", Method::Stored, b"hello")]);
        bytes[HEADER_LEN as usize] ^= 0xff;
        let mut container = Container::open(Cursor::new(bytes)).unwrap();
        assert!(matches!(
            container.read("a", 1024).unwrap(),
            Err(ContainerError::Malformed(_))
        ));
        assert!(matches!(
            container.read("a", 2).unwrap(),
            Err(ContainerError::TooLarge(_))
        ));
    }
}
