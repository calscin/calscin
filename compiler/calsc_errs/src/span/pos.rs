use std::cmp::Ordering;

/// Represents a "bound" of a span's position (basically the span's region).
/// We are using a very small size to represent it (hence why we're using a [`u64`] to represent it) in order to reduce the possible cost on the AST.
///
/// In order to represent all scenarios, a [`SpanPosition`] can represent multiple things based on the mode:
/// - All of the content before a given point (*point included*)
/// - All of the content after a given point (*point included*)
/// - All of the content between a given point (*the two points are included*)
/// - No content at all
///
/// It is important to note that a length of `0` means a *true length* of `1`.
///
/// # Layout
///
/// <div class="warning">
/// This is mainly for reference purposes, you shouldn't modify SpanPositions with a bare hand.
/// </div>
///
/// The layout of the [`SpanPosition`] bit-wise is as follows:
/// ```ignore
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
/// ```ignore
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
/// ```ignore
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
/// ```ignore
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpanPositionUnit {
    PositiveInfinity,
    NegativeInfinity,
    Real(u64),
}

impl SpanPosition {
    const HEADER_MASK: u64 = 0b11;

    const MODE_EBEFORE: u8 = 0b00;
    const MODE_EAFTER: u8 = 0b01;
    const MODE_BETWEEN: u8 = 0b10;
    const MODE_BETWEEN_SPACE: u8 = 0b11;

    const EBEFORE_INDICE_MASK: u64 = (!0b11);

    const EAFTER_INDICE_MASK: u64 = !(0b11 | 1 << 63);
    const EAFTER_SPACING_MASK: u64 = 1 << 63;

    const BETWEEN_START_MASK: u64 = ((1 << 31) - 1) << 2;
    const BETWEEN_END_MASK: u64 = ((1 << 31) - 1) << 33;

    /// A Bound position that represents nothing in the source.
    pub const NOTHING: SpanPosition = const { SpanPosition::new_nothing() };

    /// A Bound position that represents everything in the source.
    pub const EVERYTHING: SpanPosition = const { SpanPosition::new_everything() };
}

/// Represents the mode of an [`SpanPosition`]. This is only used to observe the mode, the internal [`SpanPosition`] doesn't use it.
#[derive(PartialEq, Debug)]
pub enum PositionMode {
    EverythingBefore = 0b00,
    EverythingAfter = 0b01,
    Between = 0b10,
    BetweenSpaced = 0b11,
    Nothing,
}

impl SpanPosition {
    /// Creates a new span position with the *Everything Before* mode.
    ///
    /// The `point` parameter represents the indice of the point.
    ///
    /// This function returns [`None`] if the provided number is too large to be used within.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_before(5).unwrap();
    ///
    /// assert_eq!(pos.mode(), PositionMode::EverythingBefore);
    /// assert_eq!(pos.layout_indice(), Some(5));
    /// assert!(!pos.has_prev_space());
    /// ```
    ///
    #[inline]
    pub const fn new_before(point: u64) -> Option<SpanPosition> {
        let point = point.checked_shl(2);

        match point {
            Some(point) => Some(Self(Self::MODE_EBEFORE as u64 | point)),
            _ => None,
        }
    }

    /// Creates a new Span position with mode *Nothing*.
    ///
    /// Do not use this function directly, use [`SpanPosition::NOTHING`] instead.
    ///
    const fn new_nothing() -> SpanPosition {
        unsafe { Self::new_before(0).unwrap_unchecked() }
    }

    /// Creates a new span position with the *Everything After* mode.
    ///
    /// The `point` parameter represents the indice of the point. The `has_space` parameter determines whether there was a space before this point.
    ///
    /// <div class="warning">
    /// Determining that a space is previously present when the indice is 0 is a wrongly created "Everything" mode and will cause UB.
    /// </div>
    ///
    /// This function returns [`None`] if the provided number is too large to be used within.
    ///
    /// # Examples
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_after(8, true).unwrap();
    ///
    /// assert_eq!(pos.mode(), PositionMode::EverythingAfter);
    /// assert_eq!(pos.layout_indice(), Some(8));
    /// assert!(pos.has_prev_space());
    /// ```
    ///
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_after(13, false).unwrap();
    ///
    /// assert_eq!(pos.mode(), PositionMode::EverythingAfter);
    /// assert_eq!(pos.layout_indice(), Some(13));
    /// assert!(!pos.has_prev_space());
    ///
    ///
    ///
    /// ```
    ///
    #[inline]
    pub const fn new_after(point: u64, has_space: bool) -> Option<SpanPosition> {
        debug_assert!(
            point != 0 || !has_space,
            "Never space an indice 0. This would've resulted in an UB if not caught."
        );

        let shl = point.checked_shl(2);

        if point >= (1u64 << 61) || shl.is_none() {
            return None; // Cannot make SpanPosition since point is too big!
        }

        let shl = unsafe { shl.unwrap_unchecked() };

        Some(Self(
            Self::MODE_EAFTER as u64 | shl | ((has_space as u64) << 63),
        ))
    }

    /// Creates a new Span position with mode *Everything*.
    ///
    /// Do not use this function directly, use [`SpanPosition::EVERYTHING`] instead.
    const fn new_everything() -> SpanPosition {
        unsafe { Self::new_after(0, false).unwrap_unchecked() }
    }

    /// Creates a new span position with the *Between* mode.
    ///
    /// The `start` parameter represents the starting indice of the point. The `size` parameter represents the size in indices of the span. The `has_space` parameter
    /// determines whether there was a space before this point.
    ///
    /// This function returns [`None`] if the provided number is too large to be used within.
    ///
    /// # Examples
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_between(12, 8, true).unwrap();
    ///
    /// assert_eq!(pos.mode(), PositionMode::BetweenSpaced);
    /// assert_eq!(pos.layout_indice(), None);
    /// assert_eq!(pos.layout_bounds(), Some((12, 8)));
    /// assert!(pos.has_prev_space());
    /// ```
    ///
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_between(12, 13, false).unwrap();
    ///
    /// assert_eq!(pos.mode(), PositionMode::Between);
    /// assert_eq!(pos.layout_indice(), None);
    /// assert_eq!(pos.layout_bounds(), Some((12, 13)));
    /// assert!(!pos.has_prev_space());
    /// ```
    ///
    #[inline]
    pub const fn new_between(start: u32, size: u32, has_space: bool) -> Option<SpanPosition> {
        let start_shl = (start as u64).checked_shl(2);
        let size_shl = (size as u64).checked_shl(33);

        if start >= (1u32 << 31)
            || size >= (1u32 << 31)
            || start_shl.is_none()
            || size_shl.is_none()
        {
            return None;
        }

        let start_shl = unsafe { start_shl.unwrap_unchecked() };
        let size_shl = unsafe { size_shl.unwrap_unchecked() };

        let mode = if has_space {
            Self::MODE_BETWEEN_SPACE as u64
        } else {
            Self::MODE_BETWEEN as u64
        };

        Some(Self(mode | start_shl | size_shl))
    }

    /// Obtains the mode of the Span position.
    ///
    /// The mode is determined by the *Mode bit* and the *Additional Flags* bit.
    ///
    /// Internally, the *Nothing* mode is represented as a `0` indice *Everything Before* mode and the *Everything* mode
    /// is represented as a `0` indice *Everything After* mode
    ///
    /// # Examples
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_before(12).unwrap();
    ///
    /// assert_eq!(pos.mode(), PositionMode::EverythingBefore);
    /// ```
    ///
    #[inline]
    pub const fn mode(&self) -> PositionMode {
        let masked = (self.0 & Self::HEADER_MASK) as u8;

        if masked != Self::MODE_EAFTER {
            return unsafe { std::mem::transmute::<u8, PositionMode>(masked) }; // Safe because the enum entries each have a mask value.
        }

        match self.0 & Self::EBEFORE_INDICE_MASK != 0 {
            true => PositionMode::EverythingAfter,
            false => PositionMode::Nothing,
        }
    }

    /// Checks if the Span position is *bounded*. A span position is bounded if both bound indexes are known.
    /// This basically matches the *Between* mode, and is there since computing it is more trivial than [`mode()`](Self::mode).
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos_a: SpanPosition = SpanPosition::new_after(12, true).unwrap();
    /// let pos_b: SpanPosition = SpanPosition::new_between(12, 5, true).unwrap();
    ///
    /// assert!(!pos_a.is_bounded());
    /// assert!(pos_b.is_bounded());
    /// ```
    ///
    #[inline]
    pub fn is_bounded(&self) -> bool {
        (self.0 & 0b10) != 0
    }

    /// Determines if the span position has a space before it (*from the span's metadata*).
    ///
    /// Be mindful that the following can never have a space:
    /// - *Everything before* mode
    /// - *Nothing* mode
    /// - *Everything* mode
    ///
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_before(5).unwrap();
    /// assert!(!pos.has_prev_space());
    ///
    /// let pos: SpanPosition = SpanPosition::new_after(5, true).unwrap();
    /// assert!(pos.has_prev_space());
    /// ```
    ///
    #[inline]
    pub const fn has_prev_space(&self) -> bool {
        match self.mode() {
            PositionMode::EverythingBefore | PositionMode::Between | PositionMode::Nothing => false,
            PositionMode::BetweenSpaced => true,
            PositionMode::EverythingAfter => (self.0 & Self::EAFTER_SPACING_MASK) != 0,
        }
    }

    /// Obtains the **unique point** indice from the mode layout.
    ///
    /// This is only available on modes that have a single point, which are:
    /// - *Everything before* mode
    /// - *Everything after* mode
    /// - *Everything* mode
    /// - *Nothing* mode
    ///
    /// This function [`None`] if an incompatible mode is given and the layout point's indice within a [`Some`] if the mode is valid.
    ///
    /// The *Everything* and *Nothing* modes are guaranteed to return `0` to this function.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_before(5).unwrap();
    /// let pos_between: SpanPosition = SpanPosition::new_between(1, 2, true).unwrap();
    ///
    /// assert_eq!(pos.layout_indice(), Some(5));
    /// assert_eq!(pos_between.layout_indice(), None);
    /// ```
    ///
    #[inline]
    pub const fn layout_indice(&self) -> Option<u64> {
        match self.mode() {
            PositionMode::EverythingBefore => Some((self.0 & Self::EBEFORE_INDICE_MASK) >> 2),
            PositionMode::EverythingAfter => Some((self.0 & Self::EAFTER_INDICE_MASK) >> 2),
            _ => None,
        }
    }

    /// Obtains the **multiple point** bound from the mode layout.
    ///
    /// This is only available on modes that have two points, which is:
    /// - *Between* mode
    ///
    /// This function returns [`None`] if an incompatible mode is given and the layout bound within a [`Some`] if the mode is valid.
    ///
    /// The first field of the tuple is the start indice and the second one is the size in indices.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode};
    ///
    /// let pos: SpanPosition = SpanPosition::new_between(10, 50, true).unwrap();
    /// let pos_invalid: SpanPosition = SpanPosition::new_before(25).unwrap();
    ///
    /// assert_eq!(pos.layout_bounds(), Some((10, 50)));
    /// assert_eq!(pos_invalid.layout_bounds(), None);
    /// ```
    ///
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

    /// Obtains the size (*in indices*) of the Span's position bound.
    ///
    /// This function can be used on all modes, even ones who do not have a bound.
    ///
    /// *Single-point* modes (like *Everything before* or *Everything after*) will have a guaranteed size of `1`.
    /// The *Nothing* mode has a guaranteed size of `0`. The *Everything* is the only mode which returns a [`None`] as it is "infinite".
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode, SpanPositionUnit};
    ///
    /// let pos: SpanPosition = SpanPosition::new_between(10, 50, true).unwrap();
    /// let pos_invalid: SpanPosition = SpanPosition::new_before(1).unwrap();
    ///
    /// assert_eq!(pos.size(), SpanPositionUnit::Real(50));
    /// assert_eq!(pos_invalid.size(), SpanPositionUnit::Real(1));
    /// ```
    ///
    #[inline]
    pub const fn size(&self) -> SpanPositionUnit {
        match self.mode() {
            PositionMode::Nothing => SpanPositionUnit::Real(0),

            PositionMode::Between | PositionMode::BetweenSpaced => {
                SpanPositionUnit::Real((self.0 & Self::BETWEEN_END_MASK) >> 33)
            }

            PositionMode::EverythingBefore => {
                let indice = unsafe { self.layout_indice().unwrap_unchecked() };

                SpanPositionUnit::Real(indice)
            }

            PositionMode::EverythingAfter => SpanPositionUnit::PositiveInfinity,
        }
    }

    /// Gets the start indice of the Span's position.
    ///
    /// This is available on every mode.
    ///
    /// The *Nothing* mode is guaranteed to return [`None`] as it doesn't not have a start.
    /// The *Everything before* mode is guaranteed to return `0` as it starts *at the start*.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode, SpanPositionUnit};
    ///
    /// let pos: SpanPosition = SpanPosition::new_after(15, false).unwrap();
    ///
    /// assert_eq!(pos.get_start(), SpanPositionUnit::Real(15));
    /// ```
    ///
    #[inline]
    pub const fn get_start(&self) -> SpanPositionUnit {
        match self.mode() {
            PositionMode::Nothing => SpanPositionUnit::NegativeInfinity,
            PositionMode::EverythingBefore => SpanPositionUnit::Real(0),
            PositionMode::Between | PositionMode::BetweenSpaced => {
                SpanPositionUnit::Real((self.0 & Self::BETWEEN_START_MASK) >> 2)
            }
            PositionMode::EverythingAfter => unsafe {
                SpanPositionUnit::Real(self.layout_indice().unwrap_unchecked())
            },
        }
    }

    /// Gets the end indice of the Span's position (included).
    ///
    /// This is available on every mode.
    ///
    /// *Nothing* mode, *Everything After* and *Everything* mode all return [`None`] as they do not have an end.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, PositionMode, SpanPositionUnit};
    ///
    /// let pos: SpanPosition = SpanPosition::new_before(5).unwrap(); // Ends at indice 5 (included)
    ///
    /// assert_eq!(pos.get_end(), SpanPositionUnit::Real(5));
    /// ```
    ///
    #[inline]
    pub const fn get_end(&self) -> SpanPositionUnit {
        match self.mode() {
            PositionMode::Nothing => SpanPositionUnit::NegativeInfinity,
            PositionMode::EverythingAfter => SpanPositionUnit::PositiveInfinity,
            PositionMode::EverythingBefore => unsafe {
                SpanPositionUnit::Real(self.layout_indice().unwrap_unchecked())
            },
            PositionMode::Between | PositionMode::BetweenSpaced => {
                let (start, size) = self.layout_bounds().unwrap();

                SpanPositionUnit::Real(start + size)
            }
        }
    }

    #[inline]
    pub const fn get_region(&self) -> (SpanPositionUnit, SpanPositionUnit) {
        (self.get_start(), self.get_end())
    }

    /// Merges the two given Span positions to obtain the global region they represent.
    ///
    /// ```text
    /// ____                            ___
    /// self content between abcdef def end
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// *This function is not const because const `Ord` is unstable*.
    /// Use [`merge_sorted`](Self::merge_sorted) to use this in a `const` context (*requires to be sorted*).
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, SpanPositionUnit};
    ///
    /// let start = SpanPosition::new_between(0, 50, false).unwrap(); // Creates a 50-indice long pos that starts at indice 0
    /// let end = SpanPosition::new_between(65, 10, false).unwrap(); // Creates a 10-indice long pos that starts at indice 65
    ///
    /// let merged = start.merge(end).unwrap();
    ///
    /// assert_eq!(merged.get_start(), SpanPositionUnit::Real(0));
    /// assert_eq!(merged.get_end(), SpanPositionUnit::Real(65 + 10));
    /// ```
    ///
    #[inline]
    pub fn merge(self, end: SpanPosition) -> Option<SpanPosition> {
        let (a, b) = if self.get_region() < end.get_region() {
            (self, end)
        } else {
            (end, self)
        };

        let start = a.get_start().as_real()?;
        let end = b.get_end().as_real()?;

        let size = (end - start) as u32;

        SpanPosition::new_between(start as u32, size, a.has_prev_space())
    }

    /// A `const`-compatible variant of [`merge`](Self::merge).
    ///
    /// This function **requires** to have `self <= end` (to be already sorted as `self` being the start and `end` being the end).
    ///
    /// Using this function with unsorted positions will cause invalid positions.
    ///
    /// ```text
    /// ____                            ___
    /// self content between abcdef def end
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, SpanPositionUnit};
    ///
    /// let start = SpanPosition::new_between(0, 50, false).unwrap(); // Creates a 50-indice long pos that starts at indice 0
    /// let end = SpanPosition::new_between(65, 10, false).unwrap(); // Creates a 10-indice long pos that starts at indice 65
    ///
    /// let merged = start.merge_sorted(end).unwrap();
    ///
    /// assert_eq!(merged.get_start(), SpanPositionUnit::Real(0));
    /// assert_eq!(merged.get_end(), SpanPositionUnit::Real(65 + 10));
    /// ```
    ///
    pub const fn merge_sorted(self, end: SpanPosition) -> Option<SpanPosition> {
        let start = self.get_start().as_real();
        let end = end.get_end().as_real();

        if start.is_none() || end.is_none() {
            return None;
        }

        let start = unsafe { start.unwrap_unchecked() };
        let end = unsafe { end.unwrap_unchecked() };

        let size = (end - start) as u32;

        SpanPosition::new_between(start as u32, size, self.has_prev_space())
    }

    /// Gets a Span position that represents the region from the start (*smallest of the two pos*) until the start of the other one (*not included*).
    ///
    /// ```text
    /// ____                            ___
    /// self content between abcdef def end
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// *This function is not const because const `Ord` is unstable*.
    /// Use [`until_sorted`](Self::until_sorted) to use this in a `const` context (*requires to be sorted*).
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, SpanPositionUnit};
    ///
    /// let start = SpanPosition::new_between(0, 3, false).unwrap();
    /// let end = SpanPosition::new_between(10, 5, false).unwrap();
    ///
    /// let until = start.until(end).unwrap();
    ///
    /// assert_eq!(until.get_start(), SpanPositionUnit::Real(0));
    /// assert_eq!(until.get_end(), SpanPositionUnit::Real(9));
    /// ```
    ///
    pub fn until(self, end: SpanPosition) -> Option<SpanPosition> {
        let (max, min) = if self.get_region() < end.get_region() {
            (end, self)
        } else {
            (self, end)
        };

        let start = min.get_start().as_real()?;
        let allowed_end = max.get_start().as_real()? - 1; // -1 because the start of the next pos would be first disallowed indice

        let size = (allowed_end - start) as u32;

        SpanPosition::new_between(start as u32, size, min.has_prev_space())
    }

    /// A `const`-compatible variant of [`until`](Self::until).
    ///
    /// This function **requires** to have `self <= end` (to be already sorted as `self` being the start and `end` being the end).
    ///
    /// Using this function with unsorted positions will cause invalid positions.
    ///
    /// ```text
    /// ____                            ___
    /// self content between abcdef def endSpanPosition
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, SpanPositionUnit};
    ///
    /// let start = SpanPosition::new_between(0, 3, false).unwrap();
    /// let end = SpanPosition::new_between(10, 5, false).unwrap();
    ///
    /// let until = start.until_sorted(end).unwrap();
    ///
    /// assert_eq!(until.get_start(), SpanPositionUnit::Real(0));
    /// assert_eq!(until.get_end(), SpanPositionUnit::Real(9));
    /// ```
    ///
    pub const fn until_sorted(self, end: SpanPosition) -> Option<SpanPosition> {
        let start = self.get_start().as_real();
        let allowed_end = end.get_start().as_real();

        if start.is_none() || allowed_end.is_none() {
            return None;
        }

        let start = unsafe { start.unwrap_unchecked() };
        let allowed_end = unsafe { allowed_end.unwrap_unchecked() } - 1; // -1 because the start of the next pos would be first disallowed indice

        let size = (allowed_end - start) as u32;

        SpanPosition::new_between(start as u32, size, self.has_prev_space())
    }

    /// Obtains the Span position representing the region between the end of the start pos (*earliest pos*)
    /// and the start of the other one (*both points not included*).
    ///
    /// ```text
    /// ____                            ___
    /// self content between abcdef def end
    ///     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// *This function is not const because const `Ord` is unstable*.
    /// Use [`between_sorted`](Self::between_sorted) to use this in a `const` context (*requires to be sorted*).
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, SpanPositionUnit};
    ///
    /// let start = SpanPosition::new_between(0, 3, false).unwrap();
    /// let end = SpanPosition::new_between(15, 6, true).unwrap();
    ///
    /// let between = start.between(end).unwrap();
    ///
    /// assert_eq!(between.get_start(), SpanPositionUnit::Real(4));
    /// assert_eq!(between.get_end(), SpanPositionUnit::Real(14));
    ///
    /// ```
    ///
    pub fn between(self, end: SpanPosition) -> Option<SpanPosition> {
        let (max, min) = if self.get_region() < end.get_region() {
            (end, self)
        } else {
            (self, end)
        };

        let allowed_start = min.get_end().as_real()? + 1;
        let allowed_end = max.get_start().as_real()? - 1;

        let size = (allowed_end - allowed_start) as u32;

        SpanPosition::new_between(allowed_start as u32, size, min.has_prev_space())
    }

    /// A `const`-compatible variant of [`between`](Self::between).
    ///
    /// This function **requires** to have `self <= end` (to be already sorted as `self` being the start and `end` being the end).
    ///
    /// Using this function with unsorted positions will cause invalid positions.
    ///
    /// ```text
    /// ____                            ___
    /// self content between abcdef def end
    ///     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::pos::{SpanPosition, SpanPositionUnit};
    ///
    /// let start = SpanPosition::new_between(0, 3, false).unwrap();
    /// let end = SpanPosition::new_between(15, 6, true).unwrap();
    ///
    /// let between = start.between_sorted(end).unwrap();
    ///
    /// assert_eq!(between.get_start(), SpanPositionUnit::Real(4));
    /// assert_eq!(between.get_end(), SpanPositionUnit::Real(14));
    /// ```
    ///
    pub const fn between_sorted(self, end: SpanPosition) -> Option<SpanPosition> {
        let allowed_start = self.get_end().as_real();
        let allowed_end = end.get_start().as_real();

        if allowed_start.is_none() || allowed_end.is_none() {
            return None;
        }

        let allowed_start = unsafe { allowed_start.unwrap_unchecked() } + 1;
        let allowed_end = unsafe { allowed_end.unwrap_unchecked() } - 1;

        let size = (allowed_end - allowed_start) as u32;

        SpanPosition::new_between(allowed_start as u32, size, self.has_prev_space())
    }
}

impl SpanPositionUnit {
    pub const fn new_infinite(positive: bool) -> SpanPositionUnit {
        if positive {
            SpanPositionUnit::PositiveInfinity
        } else {
            SpanPositionUnit::NegativeInfinity
        }
    }

    pub const fn new_real(v: u64) -> SpanPositionUnit {
        SpanPositionUnit::Real(v)
    }

    pub const fn is_infinite(&self) -> bool {
        matches!(
            self,
            SpanPositionUnit::NegativeInfinity | SpanPositionUnit::PositiveInfinity
        )
    }

    pub const fn as_real(self) -> Option<u64> {
        match self {
            Self::Real(v) => Some(v),
            _ => None,
        }
    }
}

impl PartialOrd for SpanPositionUnit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::NegativeInfinity, Self::NegativeInfinity) => Some(Ordering::Equal),
            (Self::PositiveInfinity, Self::PositiveInfinity) => Some(Ordering::Equal),
            (Self::Real(v1), Self::Real(v2)) => v1.partial_cmp(v2),

            (_, Self::PositiveInfinity) => Some(Ordering::Less),
            (_, Self::NegativeInfinity) => Some(Ordering::Greater),
            (Self::PositiveInfinity, Self::Real(_)) => Some(Ordering::Greater),
            (Self::NegativeInfinity, Self::Real(_)) => Some(Ordering::Less),
        }
    }
}

impl Ord for SpanPositionUnit {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::NegativeInfinity, Self::NegativeInfinity) => Ordering::Equal,
            (Self::PositiveInfinity, Self::PositiveInfinity) => Ordering::Equal,
            (Self::Real(v1), Self::Real(v2)) => v1.cmp(v2),

            (_, Self::PositiveInfinity) => Ordering::Less,
            (_, Self::NegativeInfinity) => Ordering::Greater,
            (Self::PositiveInfinity, Self::Real(_)) => Ordering::Greater,
            (Self::NegativeInfinity, Self::Real(_)) => Ordering::Less,
        }
    }
}
