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
pub enum IkeaPress {
    InitialPress,
    ShortRelease,
    DoublePress,
    LongPress,
    LongRelease,
    Hold,
}

impl Press {
    #[must_use]
    pub fn is_long(&self) -> bool {
        self.0 > 300
    }
}

impl From<Press> for f32 {
    fn from(press: Press) -> Self {
        if press.is_long() {
            2.0
        } else {
            1.0
        }
    }
}

#[cfg(feature = "alloc")]
#[derive(Debug)]
pub struct PressLabelFormatter;

#[cfg(feature = "alloc")]
impl LabelFormatter for PressLabelFormatter {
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
