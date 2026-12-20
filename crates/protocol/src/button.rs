#[cfg(feature = "alloc")]
use crate::reading::{self, LabelFormatter};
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
    LeftLeft(crate::button::Press),
    LeftMiddle(crate::button::Press),
    LeftRight(crate::button::Press),
    RightLeftmost(crate::button::Press),
    RightLeft(crate::button::Press),
    RightRight(crate::button::Press),
    RightRightmost(crate::button::Press),
}
impl Button {
    #[must_use]
    pub fn press(&self) -> crate::button::Press {
        match self {
            Self::LeftLeft(d) => *d,
            Self::LeftMiddle(d) => *d,
            Self::LeftRight(d) => *d,
            Self::RightLeftmost(d) => *d,
            Self::RightLeft(d) => *d,
            Self::RightRight(d) => *d,
            Self::RightRightmost(d) => *d,
        }
    }
    pub fn variant_name(&self) -> &'static str {
        match self {
            Self::LeftLeft(_) => stringify!(LeftLeft),
            Self::LeftMiddle(_) => stringify!(LeftMiddle),
            Self::LeftRight(_) => stringify!(LeftRight),
            Self::RightLeftmost(_) => stringify!(RightLeftmost),
            Self::RightLeft(_) => stringify!(RightLeft),
            Self::RightRight(_) => stringify!(RightRight),
            Self::RightRightmost(_) => stringify!(RightRightmost),
        }
    }
}
impl From<Button> for f32 {
    fn from(val: Button) -> Self {
        match val {
            Button::LeftLeft(p) if p.is_long() => 2.0,
            Button::LeftMiddle(p) if p.is_long() => 2.0,
            Button::LeftRight(p) if p.is_long() => 2.0,
            Button::RightLeftmost(p) if p.is_long() => 2.0,
            Button::RightLeft(p) if p.is_long() => 2.0,
            Button::RightRight(p) if p.is_long() => 2.0,
            Button::RightRightmost(p) if p.is_long() => 2.0,
            Button::LeftLeft(_) => 1.0,
            Button::LeftMiddle(_) => 1.0,
            Button::LeftRight(_) => 1.0,
            Button::RightLeftmost(_) => 1.0,
            Button::RightLeft(_) => 1.0,
            Button::RightRight(_) => 1.0,
            Button::RightRightmost(_) => 1.0,
        }
    }
}

impl crate::IsSameAs for Button {
    fn is_same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Button::LeftLeft(_), Button::LeftLeft(_)) => true,
            (Button::LeftMiddle(_), Button::LeftMiddle(_)) => true,
            (Button::LeftRight(_), Button::LeftRight(_)) => true,
            (Button::RightLeftmost(_), Button::RightLeftmost(_)) => true,
            (Button::RightLeft(_), Button::RightLeft(_)) => true,
            (Button::RightRight(_), Button::RightRight(_)) => true,
            (Button::RightRightmost(_), Button::RightRightmost(_)) => true,
            (_, _) => false,
        }
    }
}

#[cfg(feature = "alloc")]
#[derive(Debug)]
pub struct ButtonLabelFormatter;

#[cfg(feature = "alloc")]
impl LabelFormatter for ButtonLabelFormatter {
    fn format(&self, value: f64, _: &reading::Info) -> String {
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
