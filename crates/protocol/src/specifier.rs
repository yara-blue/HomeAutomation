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
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    // Ikea symfonisk
    PlayPause,
    TrackNext,
    TrackPrevious,
    VolumeUp,
    VolumeDown,
    Dots1,
    Dots2,
}
