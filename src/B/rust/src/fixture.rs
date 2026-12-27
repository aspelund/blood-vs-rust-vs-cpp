use std::io::{self, Read};

pub struct Fixture {
    pub patterns: Vec<Vec<u8>>,
    pub haystack: Vec<u8>,
    pub repetitions: u32,
    pub keys: Keys,
    pub inserts: Vec<(i64, u64)>,
    pub queries: Vec<i64>,
    pub removals: Vec<i64>,
}

impl Fixture {
    pub fn parse(bytes: &[u8], flat: bool) -> io::Result<Self> {
        let mut reader = Reader(bytes);
        let fixture = Self {
            patterns: reader.list(Reader::short_bytes)?,
            haystack: reader.bytes_u32()?,
            repetitions: u32::from_le_bytes(reader.array()?),
            keys: reader.keys(flat)?,
            inserts: reader.list(|r| Ok((r.signed()?, u64::from_le_bytes(r.array()?))))?,
            queries: reader.list(Reader::signed)?,
            removals: reader.list(Reader::signed)?,
        };
        if !reader.0.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "trailing data"));
        }
        Ok(fixture)
    }
}

pub enum Keys {
    Boxed(Vec<Vec<u8>>),
    Flat { lengths: Vec<u8>, bytes: Vec<u8> },
}

impl Keys {
    pub fn visit(&self, mut process: impl FnMut(&[u8])) {
        match self {
            Self::Boxed(keys) => {
                for key in keys {
                    process(key);
                }
            }
            Self::Flat { lengths, bytes } => {
                let mut offset = 0;
                for &length in lengths {
                    let end = offset + length as usize;
                    process(&bytes[offset..end]);
                    offset = end;
                }
            }
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn keys(&mut self, flat: bool) -> io::Result<Keys> {
        if !flat {
            return Ok(Keys::Boxed(self.list(Self::short_bytes)?));
        }
        let mut bytes = Vec::new();
        let lengths = self.list(|reader| {
            let [length] = reader.array()?;
            bytes.extend_from_slice(reader.take(length.into())?);
            Ok(length)
        })?;
        Ok(Keys::Flat { lengths, bytes })
    }

    fn array<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut bytes = [0; N];
        self.0.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    fn signed(&mut self) -> io::Result<i64> {
        Ok(i64::from_le_bytes(self.array()?))
    }

    fn take(&mut self, length: usize) -> io::Result<&'a [u8]> {
        let (bytes, rest) = self
            .0
            .split_at_checked(length)
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        self.0 = rest;
        Ok(bytes)
    }

    fn short_bytes(&mut self) -> io::Result<Vec<u8>> {
        let [length] = self.array()?;
        Ok(self.take(length.into())?.to_vec())
    }

    fn bytes_u32(&mut self) -> io::Result<Vec<u8>> {
        let length = u32::from_le_bytes(self.array()?);
        Ok(self.take(length as usize)?.to_vec())
    }

    fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> io::Result<T>) -> io::Result<Vec<T>> {
        let length = u32::from_le_bytes(self.array()?);
        (0..length).map(|_| item(self)).collect()
    }
}
