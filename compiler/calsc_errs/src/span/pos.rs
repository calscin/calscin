/// Represents a "bound" of a span's position (basically the span's region).
/// We are using a very small size to represent it (hence why we're using a [`u64`] to represent it) in order to reduce the possible cost on the AST.
///
/// In order to represent all scenarios, a [`SpanPosition`] can represent multiple things based on the mode:
/// - All of the content before a given point (*point included*)
/// - All of the content after a given point (*point included*)
/// - All of the content between a given point (*the two points are included*)
/// - No content at all
///
/// # Structure
///
/// <div class="warning">
/// This is mainly for reference purposes, you shouldn't modify SpanPositions with a bare hand.
/// </div>
///
/// The structure of the [`SpanPosition`] bit-wise is as follows:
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
///
///
#[repr(packed(4))]
pub struct SpanPosition(u64);
