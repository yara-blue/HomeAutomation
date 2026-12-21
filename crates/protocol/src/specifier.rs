#[derive(
    strum::VariantNames,
    Clone,
    Copy,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    defmt::Format,
    postcard::experimental::max_size::MaxSize,
    PartialEq,
    Eq,
)]
/// SAFETY: must be repr(u8) or id `fn` will create undefined behavior
#[repr(u8)]
pub enum Specifier {
    // Number
    Number(u8) = 0,
    // Ikea symfonisk
    PlayPause = 1,
    TrackNext = 2,
    TrackPrevious = 3,
    VolumeUp = 4,
    VolumeDown = 5,
    Dots1 = 6,
    Dots2 = 7,
    // Other
    Left = 8,
    Right = 9,
}
