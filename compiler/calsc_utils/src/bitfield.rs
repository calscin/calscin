#[derive(Clone)]
pub struct BitField {
    shift: u32,
    width: u32,
}

impl BitField {
    #[inline]
    pub const fn first(width: u32) -> BitField {
        Self {
            shift: 64 - width,
            width,
        }
    }

    #[inline]
    pub const fn below(&self, width: u32) -> BitField {
        Self {
            shift: self.shift - width,
            width,
        }
    }

    #[inline]
    pub const fn mask(&self) -> u64 {
        (1 << self.width) - 1
    }

    #[inline]
    pub const fn get_from_raw_val(&self, raw_val: u64) -> u32 {
        ((raw_val >> self.shift) & self.mask()) as u32
    }

    #[inline]
    pub const fn set(&self, val: u32) -> u64 {
        debug_assert!(val <= self.mask() as u32);
        (val as u64) << self.shift
    }

    #[inline]
    pub const fn toobig_mask(&self, val: u32) -> u32 {
        val & !(self.mask() as u32)
    }
}
