//! Minimal strict Borsh reader (little-endian, u32 vec lengths, u8 option/enum tags).

use crate::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    Short,
    BadDiscriminator,
    BadTag,
    TooLong,
}

/// Upper bound on any vec length we accept (account data is <= 10 MiB; this stops
/// absurd lengths from allocating before the Short error triggers).
const MAX_VEC: usize = 4096;

pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    pub fn rest(&self) -> &'a [u8] {
        &self.buf[self.pos..]
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.pos.checked_add(n).ok_or(ParseError::Short)?;
        if end > self.buf.len() {
            return Err(ParseError::Short);
        }
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }
    pub fn expect_disc(&mut self, d: &[u8; 8]) -> Result<(), ParseError> {
        if self.take(8)? != d {
            return Err(ParseError::BadDiscriminator);
        }
        Ok(())
    }
    pub fn u8(&mut self) -> Result<u8, ParseError> {
        Ok(self.take(1)?[0])
    }
    pub fn u16(&mut self) -> Result<u16, ParseError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    pub fn u32(&mut self) -> Result<u32, ParseError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    pub fn u64(&mut self) -> Result<u64, ParseError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    pub fn i64(&mut self) -> Result<i64, ParseError> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    pub fn key(&mut self) -> Result<Key, ParseError> {
        Ok(self.take(32)?.try_into().unwrap())
    }
    pub fn option_tag(&mut self) -> Result<bool, ParseError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(ParseError::BadTag),
        }
    }
    pub fn vec_len(&mut self) -> Result<usize, ParseError> {
        let n = self.u32()? as usize;
        if n > MAX_VEC {
            return Err(ParseError::TooLong);
        }
        Ok(n)
    }
    pub fn vec_u8(&mut self) -> Result<Vec<u8>, ParseError> {
        let n = self.u32()? as usize;
        Ok(self.take(n)?.to_vec())
    }
    pub fn vec_keys(&mut self) -> Result<Vec<Key>, ParseError> {
        let n = self.vec_len()?;
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(self.key()?);
        }
        Ok(v)
    }
}

/// Little helper for tests and for building CPI data.
#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u8(&mut self, v: u8) -> &mut Self { self.0.push(v); self }
    pub fn u16(&mut self, v: u16) -> &mut Self { self.0.extend_from_slice(&v.to_le_bytes()); self }
    pub fn u32(&mut self, v: u32) -> &mut Self { self.0.extend_from_slice(&v.to_le_bytes()); self }
    pub fn u64(&mut self, v: u64) -> &mut Self { self.0.extend_from_slice(&v.to_le_bytes()); self }
    pub fn i64(&mut self, v: i64) -> &mut Self { self.0.extend_from_slice(&v.to_le_bytes()); self }
    pub fn bytes(&mut self, v: &[u8]) -> &mut Self { self.0.extend_from_slice(v); self }
    pub fn vec_u8(&mut self, v: &[u8]) -> &mut Self { self.u32(v.len() as u32).bytes(v) }
    pub fn vec_keys(&mut self, v: &[Key]) -> &mut Self {
        self.u32(v.len() as u32);
        for k in v { self.bytes(k); }
        self
    }
}
