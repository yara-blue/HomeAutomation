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
}

impl Specifier {
    // TODO: strum?
    pub fn variant_name(&self) -> &'static str {
        match self {
            Self::One => stringify!(One),
            Self::Two => stringify!(Two),
            Self::Three => stringify!(Three),
            Self::Four => stringify!(Four),
            Self::Five => stringify!(Five),
            Self::Six => stringify!(Six),
            Self::Seven => stringify!(Seven),
        }
    }
}
