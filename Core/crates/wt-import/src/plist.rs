//! Apple's binary property lists (104): the form Safari keeps its bookmarks
//! in.
//!
//! What Safari's file uses, read from the bytes as they are, and no more: an
//! object is read only when it is asked for, by its number, and every place
//! and count is checked against the file before it is used, for the file is
//! another program's and may have been meddled with. Nothing here panics.
//!
//! The form, as Apple's CoreFoundation writes it: the bytes `bplist00`; the
//! objects, one after another; a table of where each object starts; and 32
//! bytes at the end, which say how wide the table's entries and an object's
//! numbers for others are, how many objects there are, which is the top
//! one, and where the table starts. Every number is big-endian.
//!
//! An object may be used by many others: Apple's writer writes a string such
//! as `Children` once, however many folders have it. So a file meddled with
//! could make a short file a long read (one long title for a million
//! bookmarks, say), and the reader reads no more than eight times the file's
//! bytes, and a mebibyte more: every byte of an object it reads, and every
//! number of one it follows, counts.

use std::cell::Cell;

/// Why bytes are no property list this reader reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Malformed {
    /// Not `bplist00`, or too short to be one.
    Header,
    /// The 32 bytes at the end do not describe this file.
    Trailer,
    /// An object starts outside the objects.
    Place,
    /// An object names one the table does not have.
    Number,
    /// What an object holds runs past the objects.
    Count,
    /// An object of a kind this reader does not read.
    Kind,
    /// More read than a file of this size should take.
    Work,
}

/// An object's number: its place in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Ref(usize);

/// An array's or a set's objects, or a dictionary's keys or its values: the
/// numbers of objects as the file holds them, each read as it is followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Refs<'a> {
    bytes: &'a [u8],
    count: usize,
}

/// A dictionary: its keys and its values, in the file's order, the first
/// key's value the first value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Dict<'a> {
    keys: Refs<'a>,
    values: Refs<'a>,
}

/// An object, as far as it is read: an array or a dictionary is the numbers
/// of its objects, each read when it is asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Object<'a> {
    Null,
    Bool(bool),
    Int(i128),
    Real(f64),
    /// Seconds since the first moment of 2001, UTC.
    Date(f64),
    Data(&'a [u8]),
    String(String),
    Uid(u64),
    Array(Refs<'a>),
    Set(Refs<'a>),
    Dict(Dict<'a>),
}

const HEADER: &[u8] = b"bplist00";
const TRAILER: usize = 32;

/// How much more than its own bytes a file's reading may read.
const WORK_PER_BYTE: u64 = 8;
/// And what any file's may, however short.
const WORK_AT_LEAST: u64 = 1 << 20;

/// A binary property list, checked as far as its trailer says.
pub(crate) struct Plist<'a> {
    bytes: &'a [u8],
    /// Where the table starts, and so where the objects end.
    table: usize,
    offset_width: usize,
    ref_width: usize,
    objects: usize,
    top: Ref,
    /// What may be read, and what has been.
    budget: u64,
    spent: Cell<u64>,
}

impl<'a> Plist<'a> {
    /// The list in `bytes`, where its header and its trailer say it is one:
    /// the table between the objects and the trailer, filling it exactly.
    pub(crate) fn parse(bytes: &'a [u8]) -> Result<Plist<'a>, Malformed> {
        if bytes.len() < HEADER.len() + 1 + TRAILER || !bytes.starts_with(HEADER) {
            return Err(Malformed::Header);
        }
        let end = bytes.len() - TRAILER;
        let trailer = bytes.get(end..).ok_or(Malformed::Trailer)?;
        let field = |from: usize, to: usize| {
            trailer
                .get(from..to)
                .map(big_endian)
                .and_then(|value| usize::try_from(value).ok())
                .ok_or(Malformed::Trailer)
        };
        let offset_width = field(6, 7)?;
        let ref_width = field(7, 8)?;
        let objects = field(8, 16)?;
        let top = field(16, 24)?;
        let table = field(24, 32)?;
        let widths = 1..=8;
        // Widths of a byte to eight; a top object the table has, and so at
        // least one object; and a table after the header.
        if !widths.contains(&offset_width)
            || !widths.contains(&ref_width)
            || top >= objects
            || table <= HEADER.len()
        {
            return Err(Malformed::Trailer);
        }
        let table_end = objects
            .checked_mul(offset_width)
            .and_then(|size| size.checked_add(table))
            .ok_or(Malformed::Trailer)?;
        if table_end != end {
            return Err(Malformed::Trailer);
        }
        let budget = wide(bytes.len())
            .saturating_mul(WORK_PER_BYTE)
            .saturating_add(WORK_AT_LEAST);
        Ok(Plist {
            bytes,
            table,
            offset_width,
            ref_width,
            objects,
            top: Ref(top),
            budget,
            spent: Cell::new(0),
        })
    }

    /// The top object: for Safari's file, the dictionary of its root.
    pub(crate) const fn top(&self) -> Ref {
        self.top
    }

    /// The object with this number.
    pub(crate) fn object(&self, at: Ref) -> Result<Object<'a>, Malformed> {
        let (marker, body) = self.marker(at)?;
        let info = marker & 0x0f;
        match marker >> 4 {
            0x0 => match info {
                0x0 => Ok(Object::Null),
                0x8 => Ok(Object::Bool(false)),
                0x9 => Ok(Object::Bool(true)),
                _ => Err(Malformed::Kind),
            },
            0x1 => self.int(info, body).map(|(value, _)| Object::Int(value)),
            0x2 => match info {
                0x2 => {
                    let bytes = self.fixed::<4>(body)?;
                    Ok(Object::Real(f64::from(f32::from_be_bytes(bytes))))
                }
                0x3 => Ok(Object::Real(f64::from_be_bytes(self.fixed::<8>(body)?))),
                _ => Err(Malformed::Kind),
            },
            0x3 if info == 0x3 => Ok(Object::Date(f64::from_be_bytes(self.fixed::<8>(body)?))),
            0x4 => self.counted(info, body, 1).map(Object::Data),
            0x5 => {
                let bytes = self.counted(info, body, 1)?;
                Ok(Object::String(String::from_utf8_lossy(bytes).into_owned()))
            }
            0x6 => {
                let units: Vec<u16> = units(self.counted(info, body, 2)?).collect();
                Ok(Object::String(String::from_utf16_lossy(&units)))
            }
            0x8 => {
                let width = usize::from(info) + 1;
                if width > 8 {
                    return Err(Malformed::Kind);
                }
                self.take(body, width)
                    .map(|bytes| Object::Uid(big_endian(bytes)))
            }
            0xA => self.list(info, body).map(|(refs, _)| Object::Array(refs)),
            0xC => self.list(info, body).map(|(refs, _)| Object::Set(refs)),
            0xD => {
                // Every key's number, then every value's.
                let (keys, after) = self.list(info, body)?;
                let values = Refs {
                    bytes: self.take(after, keys.bytes.len())?,
                    count: keys.count,
                };
                Ok(Object::Dict(Dict { keys, values }))
            }
            _ => Err(Malformed::Kind),
        }
    }

    /// The numbers of objects, each checked as it is read.
    pub(crate) fn refs(&self, refs: Refs<'a>) -> impl Iterator<Item = Result<Ref, Malformed>> {
        refs.bytes
            .chunks_exact(self.ref_width)
            .map(|number| self.charge(number.len()).and_then(|()| self.number(number)))
    }

    /// The value a dictionary has for the first of its keys that is this
    /// string, where it has one.
    pub(crate) fn get(&self, dict: &Dict<'a>, key: &str) -> Result<Option<Ref>, Malformed> {
        let mut values = self.refs(dict.values);
        for name in self.refs(dict.keys) {
            let value = values.next();
            if self.is_text(name?, key)? {
                return value.transpose();
            }
        }
        Ok(None)
    }

    /// The text of an object that is a string; nothing for any other.
    pub(crate) fn string(&self, at: Ref) -> Result<Option<String>, Malformed> {
        Ok(match self.object(at)? {
            Object::String(text) => Some(text),
            _ => None,
        })
    }

    /// Whether an object is a string, and this one: told without reading
    /// more of it than its length, where that is not this one's.
    pub(crate) fn is_text(&self, at: Ref, text: &str) -> Result<bool, Malformed> {
        let (marker, body) = self.marker(at)?;
        let info = marker & 0x0f;
        match marker >> 4 {
            0x5 => {
                if self.count(info, body)?.0 != text.len() {
                    return Ok(false);
                }
                Ok(self.counted(info, body, 1)? == text.as_bytes())
            }
            0x6 => {
                if self.count(info, body)?.0 != text.encode_utf16().count() {
                    return Ok(false);
                }
                Ok(units(self.counted(info, body, 2)?).eq(text.encode_utf16()))
            }
            _ => Ok(false),
        }
    }

    /// Counts what is read, and says where it is more than the file may
    /// take: from then on, of every read.
    fn charge(&self, bytes: usize) -> Result<(), Malformed> {
        let spent = self.spent.get().saturating_add(wide(bytes));
        self.spent.set(spent);
        if spent > self.budget {
            return Err(Malformed::Work);
        }
        Ok(())
    }

    /// An object's marker, read, and where what follows it starts.
    fn marker(&self, at: Ref) -> Result<(u8, usize), Malformed> {
        let start = self.start(at)?;
        self.charge(1)?;
        let marker = *self.bytes.get(start).ok_or(Malformed::Place)?;
        Ok((marker, start + 1))
    }

    /// Where an object starts, as the table says: within the objects.
    fn start(&self, at: Ref) -> Result<usize, Malformed> {
        if at.0 >= self.objects {
            return Err(Malformed::Number);
        }
        let entry =
            at.0.checked_mul(self.offset_width)
                .and_then(|offset| offset.checked_add(self.table))
                .ok_or(Malformed::Number)?;
        let start = entry
            .checked_add(self.offset_width)
            .and_then(|end| self.bytes.get(entry..end))
            .map(big_endian)
            .and_then(|start| usize::try_from(start).ok())
            .ok_or(Malformed::Place)?;
        if start < HEADER.len() || start >= self.table {
            return Err(Malformed::Place);
        }
        Ok(start)
    }

    /// An object's number, where the table has it.
    fn number(&self, bytes: &[u8]) -> Result<Ref, Malformed> {
        match usize::try_from(big_endian(bytes)) {
            Ok(number) if number < self.objects => Ok(Ref(number)),
            _ => Err(Malformed::Number),
        }
    }

    /// `count` bytes from `at`, within the objects.
    fn take(&self, at: usize, count: usize) -> Result<&'a [u8], Malformed> {
        let end = at.checked_add(count).ok_or(Malformed::Count)?;
        if end > self.table {
            return Err(Malformed::Count);
        }
        self.bytes.get(at..end).ok_or(Malformed::Count)
    }

    /// `N` bytes from `at`, within the objects.
    fn fixed<const N: usize>(&self, at: usize) -> Result<[u8; N], Malformed> {
        <[u8; N]>::try_from(self.take(at, N)?).map_err(|_| Malformed::Count)
    }

    /// An integer's value, and where it ends: of 1, 2 or 4 bytes unsigned,
    /// of 8 signed, and of 16 signed, as Apple writes a number past what 8
    /// bytes hold.
    fn int(&self, info: u8, at: usize) -> Result<(i128, usize), Malformed> {
        let value = match info {
            0..=2 => i128::from(big_endian(self.take(at, 1 << info)?)),
            3 => i128::from(i64::from_be_bytes(self.fixed::<8>(at)?)),
            4 => i128::from_be_bytes(self.fixed::<16>(at)?),
            _ => return Err(Malformed::Kind),
        };
        Ok((value, at + (1 << info)))
    }

    /// How many things an object holds, and where they start: the low half
    /// of its marker, or where that is 15, the integer that follows it.
    fn count(&self, info: u8, at: usize) -> Result<(usize, usize), Malformed> {
        if info < 0x0f {
            return Ok((usize::from(info), at));
        }
        let marker = *self.take(at, 1)?.first().ok_or(Malformed::Count)?;
        if marker >> 4 != 0x1 {
            return Err(Malformed::Count);
        }
        let (count, end) = self.int(marker & 0x0f, at + 1)?;
        let count = usize::try_from(count).map_err(|_| Malformed::Count)?;
        Ok((count, end))
    }

    /// What an object holds of things `width` bytes wide, read.
    fn counted(&self, info: u8, body: usize, width: usize) -> Result<&'a [u8], Malformed> {
        let (count, at) = self.count(info, body)?;
        let size = count.checked_mul(width).ok_or(Malformed::Count)?;
        self.charge(size)?;
        self.take(at, size)
    }

    /// The numbers an array, a set or a dictionary's keys hold, and where
    /// they end.
    fn list(&self, info: u8, body: usize) -> Result<(Refs<'a>, usize), Malformed> {
        let (count, at) = self.count(info, body)?;
        let size = count.checked_mul(self.ref_width).ok_or(Malformed::Count)?;
        let bytes = self.take(at, size)?;
        Ok((Refs { bytes, count }, at + size))
    }
}

/// A big-endian number of at most 8 bytes.
fn big_endian(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |value, &byte| (value << 8) | u64::from(byte))
}

/// UTF-16's units, big-endian.
fn units(bytes: &[u8]) -> impl Iterator<Item = u16> + '_ {
    let (pairs, _) = bytes.as_chunks::<2>();
    pairs.iter().map(|&pair| u16::from_be_bytes(pair))
}

/// A length as a count of bytes read.
fn wide(length: usize) -> u64 {
    u64::try_from(length).unwrap_or(u64::MAX)
}

/// Binary property lists written by a test, as Apple's writer lays them out:
/// any objects, in any order, with any of them shared, for the readers'
/// tests to give them shapes a file of Apple's has and shapes no file should.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]
pub(crate) mod write {
    /// An object to be written, by number.
    enum Stored {
        /// Its bytes, marker and all.
        Bytes(Vec<u8>),
        /// An array's or a set's marker's high half, and its objects.
        List(u8, Vec<usize>),
        /// A dictionary's keys and values.
        Dict(Vec<(usize, usize)>),
    }

    /// A list being written: each method writes one object and answers its
    /// number.
    #[derive(Default)]
    pub(crate) struct Writer {
        objects: Vec<Stored>,
    }

    impl Writer {
        fn add(&mut self, stored: Stored) -> usize {
            self.objects.push(stored);
            self.objects.len() - 1
        }

        /// The number the next object written will have.
        pub(crate) fn next(&self) -> usize {
            self.objects.len()
        }

        /// An object as its bytes, marker and all, however wrong.
        pub(crate) fn raw(&mut self, bytes: &[u8]) -> usize {
            self.add(Stored::Bytes(bytes.to_vec()))
        }

        /// A string: ASCII where it is, else UTF-16, as Apple's writer
        /// chooses.
        pub(crate) fn string(&mut self, text: &str) -> usize {
            if !text.is_ascii() {
                return self.utf16(text);
            }
            let mut bytes = counted(0x50, text.len());
            bytes.extend_from_slice(text.as_bytes());
            self.raw(&bytes)
        }

        /// A string in UTF-16, as another writer might write one that is
        /// ASCII.
        pub(crate) fn utf16(&mut self, text: &str) -> usize {
            let units: Vec<u16> = text.encode_utf16().collect();
            let mut bytes = counted(0x60, units.len());
            for unit in units {
                bytes.extend_from_slice(&unit.to_be_bytes());
            }
            self.raw(&bytes)
        }

        pub(crate) fn int(&mut self, value: i64) -> usize {
            let mut bytes = vec![0x13];
            bytes.extend_from_slice(&value.to_be_bytes());
            self.raw(&bytes)
        }

        pub(crate) fn bool(&mut self, value: bool) -> usize {
            self.raw(&[if value { 0x09 } else { 0x08 }])
        }

        pub(crate) fn array(&mut self, items: &[usize]) -> usize {
            self.add(Stored::List(0xA0, items.to_vec()))
        }

        pub(crate) fn set(&mut self, items: &[usize]) -> usize {
            self.add(Stored::List(0xC0, items.to_vec()))
        }

        /// A dictionary of keys that are strings, each written anew, then
        /// the dictionary.
        pub(crate) fn dict(&mut self, pairs: &[(&str, usize)]) -> usize {
            let pairs = pairs
                .iter()
                .map(|&(key, value)| (self.string(key), value))
                .collect();
            self.add(Stored::Dict(pairs))
        }

        /// A dictionary of objects already written.
        pub(crate) fn dict_of(&mut self, pairs: &[(usize, usize)]) -> usize {
            self.add(Stored::Dict(pairs.to_vec()))
        }

        /// The file, its top object `top`: numbers of objects one byte wide
        /// where there are fewer than 256 objects, else two; the table's
        /// entries four bytes wide.
        pub(crate) fn finish(&self, top: usize) -> Vec<u8> {
            let ref_width: usize = if self.objects.len() < 256 { 1 } else { 2 };
            let number = |value: usize| -> Vec<u8> {
                let bytes = u64::try_from(value).unwrap().to_be_bytes();
                bytes[8 - ref_width..].to_vec()
            };
            let mut file = b"bplist00".to_vec();
            let mut offsets = Vec::new();
            for stored in &self.objects {
                offsets.push(file.len());
                match stored {
                    Stored::Bytes(bytes) => file.extend_from_slice(bytes),
                    Stored::List(marker, items) => {
                        file.extend(counted(*marker, items.len()));
                        for &item in items {
                            file.extend(number(item));
                        }
                    }
                    Stored::Dict(pairs) => {
                        file.extend(counted(0xD0, pairs.len()));
                        for &(key, _) in pairs {
                            file.extend(number(key));
                        }
                        for &(_, value) in pairs {
                            file.extend(number(value));
                        }
                    }
                }
            }
            let table = file.len();
            for offset in offsets {
                file.extend_from_slice(&u32::try_from(offset).unwrap().to_be_bytes());
            }
            file.extend_from_slice(&[0, 0, 0, 0, 0, 0, 4, u8::try_from(ref_width).unwrap()]);
            for value in [self.objects.len(), top, table] {
                file.extend_from_slice(&u64::try_from(value).unwrap().to_be_bytes());
            }
            file
        }
    }

    /// A marker with its count: in its low half, or, from 15, after it as an
    /// integer object.
    fn counted(marker: u8, count: usize) -> Vec<u8> {
        if count < 15 {
            return vec![marker | u8::try_from(count).unwrap()];
        }
        let mut bytes = vec![marker | 0x0f];
        if let Ok(count) = u8::try_from(count) {
            bytes.extend_from_slice(&[0x10, count]);
        } else if let Ok(count) = u16::try_from(count) {
            bytes.push(0x11);
            bytes.extend_from_slice(&count.to_be_bytes());
        } else {
            bytes.push(0x12);
            bytes.extend_from_slice(&u32::try_from(count).unwrap().to_be_bytes());
        }
        bytes
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test fails the way its assertions do"
)]
mod tests {
    use super::write::Writer;
    use super::*;

    /// A list of every kind Safari's file uses, as Apple's own tool wrote it
    /// on macOS 27.2 (`plutil -convert binary1`) from `kinds.xml` beside it.
    const KINDS: &[u8] = include_bytes!("../../../../Fixtures/import/safari/kinds.plist");

    fn dict<'a>(plist: &Plist<'a>, at: Ref) -> Dict<'a> {
        match plist.object(at).unwrap() {
            Object::Dict(dict) => dict,
            other => panic!("{other:?} is no dictionary"),
        }
    }

    fn refs<'a>(plist: &Plist<'a>, refs: Refs<'a>) -> Vec<Ref> {
        plist.refs(refs).collect::<Result<_, _>>().unwrap()
    }

    /// The top dictionary's value for `key`, read.
    fn value<'a>(plist: &Plist<'a>, key: &str) -> Object<'a> {
        let top = dict(plist, plist.top());
        let at = plist.get(&top, key).unwrap().unwrap();
        plist.object(at).unwrap()
    }

    #[test]
    fn every_kind_safaris_file_uses_is_read_as_apples_tool_writes_it() {
        let plist = Plist::parse(KINDS).unwrap();
        let string = |key: &str| match value(&plist, key) {
            Object::String(text) => text,
            other => panic!("{key} is {other:?}"),
        };
        assert_eq!(string("ascii"), "Children");
        // UTF-16, with a character beyond the first 65,536 as two units.
        assert_eq!(string("utf16"), "Café ☕ news 🐯");
        // Fifteen and more: a count after the marker.
        assert_eq!(string("long"), "A title of twenty-nine bytes.");
        for (key, number) in [
            ("one", 1_i128),
            ("byte", 200),
            ("two", 300),
            ("four", 70_000),
            ("eight", 5_000_000_000),
            ("negative", -2),
            ("largest", i128::from(u64::MAX)),
        ] {
            assert_eq!(value(&plist, key), Object::Int(number), "{key}");
        }
        assert_eq!(value(&plist, "real"), Object::Real(1.5));
        // A second after the first moment of 2001.
        assert_eq!(value(&plist, "date"), Object::Date(1.0));
        assert_eq!(value(&plist, "yes"), Object::Bool(true));
        assert_eq!(value(&plist, "no"), Object::Bool(false));
        assert_eq!(value(&plist, "data"), Object::Data(&[0, 1, 2]));
        let Object::Array(list) = value(&plist, "list") else {
            panic!("the list is no array");
        };
        assert_eq!(list.count, 16);
        let texts: Vec<String> = refs(&plist, list)
            .into_iter()
            .map(|at| plist.string(at).unwrap().unwrap())
            .collect();
        let wanted: Vec<String> = (1..=16).map(|n| format!("item {n}")).collect();
        assert_eq!(texts, wanted);
        // Apple's writer writes a string once, however often it is used.
        let Object::Array(shared) = value(&plist, "shared") else {
            panic!("shared is no array");
        };
        let shared = refs(&plist, shared);
        assert_eq!(shared.len(), 2);
        assert_eq!(shared[0], shared[1]);
        assert_eq!(
            plist.string(shared[0]).unwrap().as_deref(),
            Some("Children")
        );
        // Seventeen keys, a key it has not, and an object that is no string.
        let top = dict(&plist, plist.top());
        assert_eq!(top.keys.count, 17);
        assert_eq!(plist.get(&top, "nothing").unwrap(), None);
        let one = plist.get(&top, "one").unwrap().unwrap();
        assert_eq!(plist.string(one).unwrap(), None);
        assert!(!plist.is_text(one, "one").unwrap());
    }

    /// Kinds Apple's tool does not write from a list in words: a real of four
    /// bytes, and a uid.
    #[test]
    fn a_real_of_four_bytes_and_a_uid_are_read() {
        let mut writer = Writer::default();
        let real = writer.raw(&[0x22, 0x3f, 0xc0, 0x00, 0x00]);
        let uid = writer.raw(&[0x81, 0x01, 0x02]);
        let top = writer.array(&[real, uid]);
        let file = writer.finish(top);
        let plist = Plist::parse(&file).unwrap();
        assert_eq!(plist.object(Ref(real)).unwrap(), Object::Real(1.5));
        assert_eq!(plist.object(Ref(uid)).unwrap(), Object::Uid(0x0102));
    }

    #[test]
    fn what_a_test_writes_is_read_back() {
        let mut writer = Writer::default();
        let names: Vec<usize> = (0..300).map(|n| writer.string(&format!("{n}"))).collect();
        let list = writer.array(&names);
        let set = writer.set(&names[..2]);
        let yes = writer.bool(true);
        let number = writer.int(-7);
        let top = writer.dict(&[
            ("list", list),
            ("set", set),
            ("yes", yes),
            ("number", number),
        ]);
        let bytes = writer.finish(top);
        let plist = Plist::parse(&bytes).unwrap();
        let Object::Array(list) = value(&plist, "list") else {
            panic!("the list is no array");
        };
        let list = refs(&plist, list);
        assert_eq!(list.len(), 300);
        assert_eq!(plist.string(list[299]).unwrap().as_deref(), Some("299"));
        let Object::Set(set) = value(&plist, "set") else {
            panic!("the set is no set");
        };
        assert_eq!(set.count, 2);
        assert_eq!(value(&plist, "yes"), Object::Bool(true));
        assert_eq!(value(&plist, "number"), Object::Int(-7));
    }

    #[test]
    fn a_key_is_found_as_text_in_either_form_and_by_its_whole_length() {
        let mut writer = Writer::default();
        let short = writer.string("Child");
        let long = writer.string("Childrens");
        let other = writer.utf16("Chíldren");
        let wide = writer.utf16("Children");
        let values: Vec<usize> = (0..4).map(|n| writer.int(n)).collect();
        let top = writer.dict_of(&[
            (short, values[0]),
            (long, values[1]),
            (other, values[2]),
            (wide, values[3]),
        ]);
        let file = writer.finish(top);
        let plist = Plist::parse(&file).unwrap();
        let top = dict(&plist, plist.top());
        let found = plist.get(&top, "Children").unwrap().unwrap();
        assert_eq!(plist.object(found).unwrap(), Object::Int(3));
        assert!(plist.is_text(Ref(other), "Chíldren").unwrap());
        assert!(!plist.is_text(Ref(other), "Children").unwrap());
        assert!(!plist.is_text(Ref(short), "Children").unwrap());
    }

    /// A list of one string and an array of it, with its trailer's fields
    /// as `trailer` makes them.
    fn written(trailer: impl FnOnce(&mut [u8])) -> Vec<u8> {
        let mut writer = Writer::default();
        let text = writer.string("text");
        let top = writer.array(&[text]);
        let mut bytes = writer.finish(top);
        let end = bytes.len() - TRAILER;
        trailer(&mut bytes[end..]);
        bytes
    }

    #[test]
    fn a_file_its_header_or_its_trailer_does_not_describe_is_refused() {
        assert_eq!(Plist::parse(b"").err(), Some(Malformed::Header));
        assert_eq!(Plist::parse(b"bplist00").err(), Some(Malformed::Header));
        // A header and a trailer, and not a byte of objects between them.
        let empty = [b"bplist00".as_slice(), &[0; TRAILER]].concat();
        assert_eq!(Plist::parse(&empty).err(), Some(Malformed::Header));
        let mut other = written(|_| {});
        other[7] = b'1';
        assert_eq!(Plist::parse(&other).err(), Some(Malformed::Header));
        let xml =
            b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict/></plist>";
        assert_eq!(Plist::parse(xml).err(), Some(Malformed::Header));
        assert!(Plist::parse(&written(|_| {})).is_ok());
        for (field, value) in [
            // The table's entries, and the numbers of objects, as no width.
            (6, 0),
            (6, 9),
            (7, 0),
            (7, 9),
            // No objects at all.
            (15, 0),
            // A top object the table has not.
            (23, 2),
        ] {
            let bytes = written(|trailer| trailer[field] = value);
            assert_eq!(
                Plist::parse(&bytes).err(),
                Some(Malformed::Trailer),
                "{field} {value}"
            );
        }
        // A table that does not end where the trailer starts: it starts a
        // byte late, or a byte early.
        let bytes = written(|trailer| trailer[31] += 1);
        assert_eq!(Plist::parse(&bytes).err(), Some(Malformed::Trailer));
        let bytes = written(|trailer| trailer[31] -= 1);
        assert_eq!(Plist::parse(&bytes).err(), Some(Malformed::Trailer));
        // A table said to start before the header ends.
        let bytes = written(|trailer| trailer[24..32].copy_from_slice(&4_u64.to_be_bytes()));
        assert_eq!(Plist::parse(&bytes).err(), Some(Malformed::Trailer));
        // Numbers so large that the table's size would wrap round.
        let bytes = written(|trailer| trailer[8..16].copy_from_slice(&u64::MAX.to_be_bytes()));
        assert_eq!(Plist::parse(&bytes).err(), Some(Malformed::Trailer));
        // A table that starts in the header, or where the objects should,
        // and fills the file to the trailer: a byte wide, as many entries as
        // bytes.
        for table in [0_u64, 8] {
            let mut bytes = written(|_| {});
            let entries = u64::try_from(bytes.len() - TRAILER).unwrap() - table;
            let end = bytes.len() - TRAILER;
            let trailer = &mut bytes[end..];
            trailer[6] = 1;
            trailer[8..16].copy_from_slice(&entries.to_be_bytes());
            trailer[16..24].copy_from_slice(&0_u64.to_be_bytes());
            trailer[24..32].copy_from_slice(&table.to_be_bytes());
            assert_eq!(
                Plist::parse(&bytes).err(),
                Some(Malformed::Trailer),
                "{table}"
            );
        }
    }

    #[test]
    fn an_object_that_runs_out_of_the_file_or_names_one_it_has_not_is_refused() {
        let read = |bytes: &[u8]| {
            let mut writer = Writer::default();
            let top = writer.raw(bytes);
            let file = writer.finish(top);
            let plist = Plist::parse(&file).unwrap();
            match plist.object(plist.top()) {
                Ok(Object::Array(list)) => {
                    plist.refs(list).collect::<Result<Vec<_>, _>>().map(|_| ())
                }
                read => read.map(|_| ()),
            }
        };
        // A string counted past the objects, by its marker and by the
        // integer after it.
        assert_eq!(read(&[0x55, b'a']), Err(Malformed::Count));
        assert_eq!(read(&[0x5f, 0x10, 0xff, b'a']), Err(Malformed::Count));
        // A count after the marker that is no integer, though its bytes
        // could be read as one.
        assert_eq!(
            read(&[0x5f, 0x51, 0x00, 0x02, b'a', b'b']),
            Err(Malformed::Count)
        );
        // An array of an object the table has not (the first number past its
        // last), refused as it is followed.
        assert_eq!(read(&[0xa1, 0x01]), Err(Malformed::Number));
        // A dictionary whose values run past the objects.
        assert_eq!(read(&[0xd2, 0x00, 0x00]), Err(Malformed::Count));
        // Kinds this reader does not read: UTF-8 strings, a fill byte, an
        // integer of 32 bytes, a date of another width, a uid of 9 bytes,
        // and markers Apple's form has no kind for.
        for marker in [0x71, 0x0f, 0x15, 0x32, 0x88, 0xb0, 0xe0, 0xf0] {
            assert_eq!(
                read(&[marker, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
                Err(Malformed::Kind),
                "{marker:#x}"
            );
        }

        // An object the table says starts outside the objects: past them,
        // and in the header.
        let mut writer = Writer::default();
        let top = writer.raw(&[0x09]);
        let mut file = writer.finish(top);
        let entry = file.len() - TRAILER - 4;
        file[entry..entry + 4].copy_from_slice(&1_000_u32.to_be_bytes());
        let plist = Plist::parse(&file).unwrap();
        assert_eq!(plist.object(plist.top()), Err(Malformed::Place));
        let table = u32::try_from(entry).unwrap();
        file[entry..entry + 4].copy_from_slice(&table.to_be_bytes());
        let plist = Plist::parse(&file).unwrap();
        assert_eq!(plist.object(plist.top()), Err(Malformed::Place));
        file[entry..entry + 4].copy_from_slice(&3_u32.to_be_bytes());
        let plist = Plist::parse(&file).unwrap();
        assert_eq!(plist.object(plist.top()), Err(Malformed::Place));
        // A number the table has not.
        assert_eq!(plist.object(Ref(1)), Err(Malformed::Number));
    }

    #[test]
    fn a_dictionary_holds_its_keys_then_its_values_and_an_object_may_be_shared() {
        let mut writer = Writer::default();
        let key = writer.string("Children");
        let empty = writer.array(&[]);
        let shared = writer.array(&[key, key]);
        // Fifteen pairs and more: the count after the marker, before the keys.
        let mut pairs = vec![(key, empty), (key, shared)];
        pairs.extend((0..14).map(|_| (shared, empty)));
        let top = writer.dict_of(&pairs);
        let file = writer.finish(top);
        let plist = Plist::parse(&file).unwrap();
        let top = dict(&plist, plist.top());
        assert_eq!(top.keys.count, 16);
        let keys = refs(&plist, top.keys);
        let values = refs(&plist, top.values);
        assert_eq!((keys[1], values[1]), (Ref(key), Ref(shared)));
        assert_eq!((keys[15], values[15]), (Ref(shared), Ref(empty)));
        // The first of a key written twice.
        assert_eq!(plist.get(&top, "Children").unwrap(), Some(Ref(empty)));
        let Object::Array(list) = plist.object(Ref(shared)).unwrap() else {
            panic!("shared is no array");
        };
        assert_eq!(refs(&plist, list), vec![Ref(key), Ref(key)]);
    }

    #[test]
    fn a_short_file_that_would_make_a_long_read_is_read_no_further() {
        let mut writer = Writer::default();
        let long = writer.string(&"a".repeat(1_000));
        let top = writer.array(&vec![long; 2_000]);
        let file = writer.finish(top);
        assert!(file.len() < 4_000);
        let plist = Plist::parse(&file).unwrap();
        let Object::Array(list) = plist.object(plist.top()).unwrap() else {
            panic!("the top object is no array");
        };
        // The string is read whole a thousand times and more, and then
        // refused: a mebibyte, and eight times the file.
        let mut read = 0;
        let mut refused = None;
        for at in plist.refs(list) {
            match at.and_then(|at| plist.string(at)) {
                Ok(_) => read += 1,
                Err(why) => {
                    refused = Some(why);
                    break;
                }
            }
        }
        assert!((1_040..1_080).contains(&read), "{read}");
        assert_eq!(refused, Some(Malformed::Work));
        // And from then on, every read, however small: the read refused
        // counts, so what was left of the budget is not left for the next.
        assert_eq!(plist.object(plist.top()), Err(Malformed::Work));
        assert!(plist.refs(list).all(|at| at == Err(Malformed::Work)));
    }

    #[test]
    fn every_object_read_and_every_number_followed_counts() {
        let mut writer = Writer::default();
        let item = writer.bool(true);
        let top = writer.array(&vec![item; 2_000]);
        let file = writer.finish(top);
        // An object's marker, read again and again: a mebibyte, and eight
        // times the file, of reads.
        let plist = Plist::parse(&file).unwrap();
        let reads = (0..2_000_000).position(|_| plist.object(Ref(item)).is_err());
        assert!(
            reads.is_some_and(|reads| (1_048_576..1_100_000).contains(&reads)),
            "{reads:?}"
        );
        // A list's numbers, followed again and again, and nothing read of
        // what they name.
        let plist = Plist::parse(&file).unwrap();
        let Object::Array(list) = plist.object(plist.top()).unwrap() else {
            panic!("the top object is no array");
        };
        let followed = (0..2_000).position(|_| plist.refs(list).any(|number| number.is_err()));
        assert!(
            followed.is_some_and(|times| (520..560).contains(&times)),
            "{followed:?}"
        );
    }

    #[test]
    fn a_key_is_told_from_a_long_one_by_its_length_alone() {
        let mut writer = Writer::default();
        let long = writer.string(&"k".repeat(100_000));
        let wide = writer.utf16(&"ķ".repeat(50_000));
        let short = writer.string("title");
        let value = writer.int(1);
        let top = writer.dict_of(&[(long, value), (wide, value), (short, value)]);
        let file = writer.finish(top);
        let plist = Plist::parse(&file).unwrap();
        let top = dict(&plist, plist.top());
        // A thousand lookups, each past two long keys: read whole each time,
        // they would be far more than the file may read.
        for _ in 0..1_000 {
            assert_eq!(plist.get(&top, "title").unwrap(), Some(Ref(value)));
        }
    }
}
