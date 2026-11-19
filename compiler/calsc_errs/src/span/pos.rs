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
#[repr(packed(4))]
pub struct SpanPosition(u64);

impl SpanPosition {
    pub const HEADER_MASK: u64 = 0b11;
    pub const HEADER_ADDITIONAL_MASK: u64 = 0b01;

    pub const MODE_EBEFORE: u64 = 0b00;
    pub const MODE_EAFTER: u64 = 0b01;
    pub const MODE_BETWEEN: u64 = 0b10;
    pub const MODE_BETWEEN_SPACE: u64 = 0b11;

    pub const EBEFORE_INDICE_MASK: u64 = (!0b11);

    pub const EAFTER_INDICE_MASK: u64 = !(0b11 | 1 << 63);
    pub const EAFTER_SPACING_MASK: u64 = 1 << 63;

    pub const BETWEEN_START_MASK: u64 = ((1 << 31) - 1) << 2;
    pub const BETWEEN_END_MASK: u64 = ((1 << 31) - 1) << 33;
}
