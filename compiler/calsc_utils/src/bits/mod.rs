//! Bit manipulation utilities such as utilities to store data efficiently within a number type and handle multiple layouts.

#[derive(Clone)]
pub struct BitField {
    shift: u32,
    width: u32,
}

impl BitField {
    pub const fn first(width: u32) -> BitField {
        Self {
            shift: 64 - width,
            width,
        }
    }

    pub const fn below(self, width: u32) -> BitField {
        BitField {
            shift: self.shift - width,
            width,
        }
    }

    pub const fn mask(&self) -> u64 {
        (1 << self.width) - 1
    }

    pub const fn get_from_raw_val(&self, raw_val: u64) -> u32 {
        ((raw_val >> self.shift) & self.mask()) as u32
    }

    pub const fn set(&self, val: u32) -> u64 {
        debug_assert!(val <= self.mask() as u32);
        (val as u64) << self.shift
    }

    pub const fn too_big_mask(&self, val: u32) -> u32 {
        val & !(self.mask() as u32)
    }

    pub const fn fits(&self, val: u32) -> bool {
        self.too_big_mask(val) == 0
    }
}
