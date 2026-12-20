#[cfg(feature = "alloc")]
use crate::measurement::{self, LabelFormatter};
use serde::{Deserialize, Serialize};

// Duration of the press in milliseconds
#[derive(
    Clone,
    Copy,
    Debug,
    Serialize,
    Deserialize,
    postcard::experimental::max_size::MaxSize,
    defmt::Format,
    PartialEq,
    Eq,
)]
pub struct Press(pub u16);

impl Press {
    #[must_use]
    pub fn is_long(&self) -> bool {
        self.0 > 300
    }
}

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
pub enum Button {
    One(crate::button::Press),
    Two(crate::button::Press),
    Three(crate::button::Press),
    Four(crate::button::Press),
    Five(crate::button::Press),
    Six(crate::button::Press),
    Seven(crate::button::Press),
}
impl Button {
    #[must_use]
    pub fn press(&self) -> crate::button::Press {
        match self {
            Self::One(d) => *d,
            Self::Two(d) => *d,
            Self::Three(d) => *d,
            Self::Four(d) => *d,
            Self::Five(d) => *d,
            Self::Six(d) => *d,
            Self::Seven(d) => *d,
        }
    }
    pub fn variant_name(&self) -> &'static str {
        match self {
            Self::One(_) => stringify!(LeftLeft),
            Self::Two(_) => stringify!(LeftMiddle),
            Self::Three(_) => stringify!(LeftRight),
            Self::Four(_) => stringify!(RightLeftmost),
            Self::Five(_) => stringify!(RightLeft),
            Self::Six(_) => stringify!(RightRight),
            Self::Seven(_) => stringify!(RightRightmost),
        }
    }
}
impl From<Button> for f32 {
    fn from(val: Button) -> Self {
        match val {
            Button::One(p) if p.is_long() => 2.0,
            Button::Two(p) if p.is_long() => 2.0,
            Button::Three(p) if p.is_long() => 2.0,
            Button::Four(p) if p.is_long() => 2.0,
            Button::Five(p) if p.is_long() => 2.0,
            Button::Six(p) if p.is_long() => 2.0,
            Button::Seven(p) if p.is_long() => 2.0,
            Button::One(_) => 1.0,
            Button::Two(_) => 1.0,
            Button::Three(_) => 1.0,
            Button::Four(_) => 1.0,
            Button::Five(_) => 1.0,
            Button::Six(_) => 1.0,
            Button::Seven(_) => 1.0,
        }
    }
}

impl crate::IsSameAs for Button {
    fn is_same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Button::One(_), Button::One(_)) => true,
            (Button::Two(_), Button::Two(_)) => true,
            (Button::Three(_), Button::Three(_)) => true,
            (Button::Four(_), Button::Four(_)) => true,
            (Button::Five(_), Button::Five(_)) => true,
            (Button::Six(_), Button::Six(_)) => true,
            (Button::Seven(_), Button::Seven(_)) => true,
            (_, _) => false,
        }
    }
}

#[cfg(feature = "alloc")]
#[derive(Debug)]
pub struct ButtonLabelFormatter;

#[cfg(feature = "alloc")]
impl LabelFormatter for ButtonLabelFormatter {
    fn format(&self, value: f64, _: &measurement::Info) -> String {
        match value {
            2.0 => "long press",
            1.0 => "short press",
            0.0 => "not pressed",
            _ => "ButtonLabelFormatter error",
        }
        .to_string()
    }
    fn box_clone(&self) -> Box<dyn LabelFormatter> {
        Box::new(Self)
    }
}
