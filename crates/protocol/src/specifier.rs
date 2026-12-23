#[derive(
    strum::EnumDiscriminants,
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
    // Number, max 236
    Number(u8) = 20,
    // Ikea symfonisk
    PlayPause = 0,
    TrackNext = 1,
    TrackPrevious = 2,
    VolumeUp = 3,
    VolumeDown = 4,
    Dots1 = 5,
    Dots2 = 6,
    // Other
    Left = 7,
    Right = 8,
    Unique = 9,
}

impl Specifier {
    pub(crate) fn id(&self) -> u8 {
        match self {
            Self::Number(n) => 20 + n,
            _ => SpecifierDiscriminants::from(self) as u8,
        }
    }
}
