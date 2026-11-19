/// Represents a "bound" of a span's position (basically the span's region).
/// We are using a very small size to represent it (hence why we're using a [`u64`] to represent it) in order to reduce the possible cost on the AST.
///
/// In order to represent all scenarios, a [`SpanPosition`] can represent multiple things based on the mode:
/// - All of the content before a given point (*point included*)
/// - All of the content after a given point (*point included*)
/// - All of the content between a given point (*the two points are included*)
/// - No content at all
///
/// # Layout
///
/// <div class="warning">
/// This is mainly for reference purposes, you shouldn't modify SpanPositions with a bare hand.
/// </div>
///
/// The layout of the [`SpanPosition`] bit-wise is as follows:
/// ```
/// |--------------|---------------------------|-----------------------|
/// |  ID (1 bit)  |  Additional Flags (1 bit) |  Mode Data (62 bits)  |
/// |--------------|---------------------------|-----------------------|
/// ```
/// The *ID* bit represents which mode (or part of the mode) is selected for the current position.
///
/// The *Additional Flags* bit represent additional mode properties (such has spacing tracking) for the current [`SpanPosition`].
///
/// The *Mode Data* bits are bits that are given to the mode in order to store it's metadata (if needed). Some modes do not take all of this space.
///
/// Here's the meaning of the ID and Additional Flags bits:
/// | ID Bit | Additional Flags Bit | Mode                 | Mode Description |
/// |--------|----------------------|----------------------|------------------|
/// |`0`     |`0`                   | Everything before    | Will match any content before this given point (*point included*) |
/// |`0`     |`1`                   | Everything after     | Will match any content after this given point (*point included*) |
/// |`1`     |`0`                   | Between              | Will match any content between two points (*points included*) |
/// |`1`     |`1`                   | Between (with space) | Will match any content between two points (*points included*) but also indicate a space before the starting pos  |
///
/// ## Mode-Specific Layout
/// Since modes are given *Mode Data* bits to store properties, we define the given layouts for each mode here for the sake of reference.
///
/// ### *Everything Before* layout
/// ```
/// |--------------|---------------------------|--------------------|
/// |  ID (1 bit)  |  Additional Flags (1 bit) |  Indice (62 bits)  |
/// |--------------|---------------------------|--------------------|
/// ```
/// `ID` and `Additional Flags` are part of the *common header* of [`SpanPosition`].
///
/// `Indice` represents here the byte index within the source representing the point.
///
/// If `Indice` is `0`, then this matches **Nothing** in the original source, hence making it the **Nothing** type.
///
/// *Note that we are not accouting for storing the presence of a space before this point, this is normal, since this is the start. It canot have a previous space.*
///
/// ### *Everything After* layout
/// ```
/// |--------------|---------------------------|--------------------|-------------------|
/// |  ID (1 bit)  |  Additional Flags (1 bit) |  Indice (61 bits)  |  Spacing (1 bit)  |
/// |--------------|---------------------------|--------------------|-------------------|
/// ```
/// `ID` and `Additional Flags` are part of the *common header* of [`SpanPosition`].
///
/// `Indice` represents here the byte index within the source representing the point.
/// `Spacing` represents here the presence of a space before the given indice (`0` if no space, `1` if yes).
///
/// ### *Between* and *Between (with space)*  layout
/// ```
/// |--------------|---------------------------|-------------------|-----------------|
/// |  ID (1 bit)  |  Additional Flags (1 bit) |  Start (31 bits)  |  Size (31 bits) |
/// |--------------|---------------------------|-------------------|-----------------|
/// ```
/// `ID` and `Additional Flags` are part of the *common header* of [`SpanPosition`].
///
/// `Start` represents here the byte index within the source representing the starting point.
/// `Size` represents here the size (in bytes indexes) within the source that the Span takes.
///
/// Space tracking is done independently (not in the mode data) by using the additional flag.
///
///
#[derive(Debug, Clone, PartialEq)]
#[repr(packed(4))]
pub struct SpanPosition(u64);

impl SpanPosition {
    pub const HEADER_MASK: u64 = 0b11;
    pub const HEADER_ADDITIONAL_MASK: u64 = 0b01;

    pub const MODE_EBEFORE: u8 = 0b00;
    pub const MODE_EAFTER: u8 = 0b01;
    pub const MODE_BETWEEN: u8 = 0b10;
    pub const MODE_BETWEEN_SPACE: u8 = 0b11;

    pub const EBEFORE_INDICE_MASK: u64 = (!0b11);

    pub const EAFTER_INDICE_MASK: u64 = !(0b11 | 1 << 63);
    pub const EAFTER_SPACING_MASK: u64 = 1 << 63;

    pub const BETWEEN_START_MASK: u64 = ((1 << 31) - 1) << 2;
    pub const BETWEEN_END_MASK: u64 = ((1 << 31) - 1) << 33;
}

/// Represents the mode of an [`SpanPosition`]. This is only used to observe the mode, the internal [`SpanPosition`] doesn't use it.
pub enum PositionMode {
    EverythingBefore = 0b00,
    EverythingAfter = 0b01,
    Between = 0b10,
    BetweenSpaced = 0b11,
    Nothing,
}

impl SpanPosition {
    #[inline]
    pub const fn new_before(point: u64) -> Option<SpanPosition> {
        let point = point.checked_shl(2);

        match point {
            Some(point) => Some(Self(Self::MODE_EBEFORE as u64 | point)),
            _ => None,
        }
    }

    #[inline]
    pub const fn new_after(point: u64, has_space: bool) -> Option<SpanPosition> {
        let shl = point.checked_shl(2);

        if point >= (1u64 << 61) || shl.is_none() {
            return None; // Cannot make SpanPosition since point is too big!
        }

        let shl = unsafe { shl.unwrap_unchecked() };

        Some(Self(
            Self::MODE_EAFTER as u64 | shl | ((has_space as u64) << 63),
        ))
    }

    #[inline]
    pub const fn new_between(start: u32, end: u32, has_space: bool) -> Option<SpanPosition> {
        let start_shl = (start as u64).checked_shl(2);
        let end_shl = (end as u64).checked_shl(33);

        if start >= (1u32 << 31) || end >= (1u32 << 31) || start_shl.is_none() || end_shl.is_none()
        {
            return None;
        }

        let start_shl = unsafe { start_shl.unwrap_unchecked() };
        let end_shl = unsafe { end_shl.unwrap_unchecked() };

        let mode = if has_space {
            Self::MODE_BETWEEN_SPACE as u64
        } else {
            Self::MODE_BETWEEN as u64
        };

        Some(Self(mode | start_shl | end_shl))
    }

    #[inline]
    pub const fn mode(&self) -> PositionMode {
        let masked = (self.0 & Self::HEADER_MASK) as u8;

        if masked != Self::MODE_EAFTER {
            return unsafe { std::mem::transmute::<u8, PositionMode>(masked) }; // Safe because the enum entries each have a mask value.
        }

        match self.0 & Self::EBEFORE_INDICE_MASK != 0 {
            true => PositionMode::EverythingBefore,
            false => PositionMode::Nothing,
        }
    }

    #[inline]
    pub const fn is_bounded(&self) -> bool {
        (self.0 & 0b1) == 0b1
    }

    #[inline]
    pub const fn has_prev_space(&self) -> bool {
        match self.mode() {
            PositionMode::EverythingBefore | PositionMode::Between | PositionMode::Nothing => false,
            PositionMode::BetweenSpaced => true,
            PositionMode::EverythingAfter => (self.0 & Self::EAFTER_SPACING_MASK) != 0,
        }
    }

    #[inline]
    pub const fn layout_indice(&self) -> Option<u64> {
        match self.mode() {
            PositionMode::EverythingBefore => Some((self.0 & Self::EBEFORE_INDICE_MASK) >> 2),
            PositionMode::EverythingAfter => Some((self.0 & Self::EAFTER_INDICE_MASK) >> 2),
            _ => None,
        }
    }

    #[inline]
    pub const fn layout_bounds(&self) -> Option<(u64, u64)> {
        match self.mode() {
            PositionMode::Between | PositionMode::BetweenSpaced => {
                let start = (self.0 & Self::BETWEEN_START_MASK) >> 2;
                let size = (self.0 & Self::BETWEEN_END_MASK) >> 33;

                Some((start, size))
            }
            _ => None,
        }
    }

    #[inline]
    pub const fn size(&self) -> u64 {
        match self.mode() {
            PositionMode::Nothing => 0,

            PositionMode::Between | PositionMode::BetweenSpaced => {
                (self.0 & Self::BETWEEN_END_MASK) >> 33
            }

            _ => 1,
        }
    }
}
