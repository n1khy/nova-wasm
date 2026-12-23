//! WebAssembly linear memory page allocation and safe byte reading.

use crate::trap::Trap;

pub const PAGE_SIZE: usize = 65536; // 64 KiB
pub const MAX_PAGES: usize = 65536; // 4 GiB theoretical max

#[derive(Debug, Clone)]
pub struct LinearMemory {
    bytes: Vec<u8>,
    max_pages: usize,
}

impl LinearMemory {
    pub fn new(initial_pages: usize, max_pages: Option<usize>) -> Self {
        let max_p = max_pages.unwrap_or(MAX_PAGES);
        let byte_len = initial_pages * PAGE_SIZE;
        Self {
            bytes: vec![0u8; byte_len],
            max_pages: max_p,
        }
    }

    pub fn pages(&self) -> usize {
        self.bytes.len() / PAGE_SIZE
    }

    pub fn grow(&mut self, additional_pages: usize) -> i32 {
        let current_pages = self.pages();
        let Some(new_pages) = current_pages.checked_add(additional_pages) else {
            return -1;
        };
        if new_pages > self.max_pages {
            return -1;
        }
        let Some(new_len) = new_pages.checked_mul(PAGE_SIZE) else {
            return -1;
        };

        self.bytes.resize(new_len, 0);
        current_pages as i32
    }

    pub fn read_u8(&self, offset: usize) -> Result<u8, Trap> {
        self.bytes.get(offset).copied().ok_or(Trap::OutOfBoundsMemoryAccess)
    }

    pub fn write_u8(&mut self, offset: usize, val: u8) -> Result<(), Trap> {
        if offset >= self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        self.bytes[offset] = val;
        Ok(())
    }

    pub fn read_i32(&self, offset: usize) -> Result<i32, Trap> {
        let end = offset.checked_add(4).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        if end > self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        let slice = &self.bytes[offset..end];
        Ok(i32::from_le_bytes(slice.try_into().unwrap()))
    }

    pub fn write_i32(&mut self, offset: usize, val: i32) -> Result<(), Trap> {
        let end = offset.checked_add(4).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        if end > self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        self.bytes[offset..end].copy_from_slice(&val.to_le_bytes());
        Ok(())
    }

    pub fn read_i64(&self, offset: usize) -> Result<i64, Trap> {
        let end = offset.checked_add(8).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        if end > self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        let slice = &self.bytes[offset..end];
        Ok(i64::from_le_bytes(slice.try_into().unwrap()))
    }

    pub fn write_i64(&mut self, offset: usize, val: i64) -> Result<(), Trap> {
        let end = offset.checked_add(8).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        if end > self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        self.bytes[offset..end].copy_from_slice(&val.to_le_bytes());
        Ok(())
    }

    pub fn memory_fill(&mut self, dest: usize, val: u8, count: usize) -> Result<(), Trap> {
        let end = dest.checked_add(count).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        if end > self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        self.bytes[dest..end].fill(val);
        Ok(())
    }

    pub fn memory_copy(&mut self, dest: usize, src: usize, count: usize) -> Result<(), Trap> {
        let dest_end = dest.checked_add(count).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        let src_end = src.checked_add(count).ok_or(Trap::OutOfBoundsMemoryAccess)?;
        if dest_end > self.bytes.len() || src_end > self.bytes.len() {
            return Err(Trap::OutOfBoundsMemoryAccess);
        }
        self.bytes.copy_within(src..src_end, dest);
        Ok(())
    }
}
