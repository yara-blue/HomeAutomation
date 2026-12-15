#[cfg(feature = "alloc")]
use crate::affector::{Control, ControlValue};
use crate::button_enum;
#[cfg(feature = "alloc")]
use crate::reading::tree::{Id, Item, ItemMut, Tree};
#[cfg(feature = "alloc")]
use crate::reading::FloatLabelFormatter;
#[cfg(feature = "alloc")]
use crate::reading::Info;
#[cfg(feature = "alloc")]
use crate::{affector, Unit};

use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

button_enum! {
    /// All button are on the headboard of the bed. As seen from the foot of the
    /// bed it looks like this:
    ///
    /// LR----------------------------|
    /// |--------------|--------------|
    /// |-----------321|123-----------|
    /// |654-----------|-----------456|
    ///
    /// Legend:
    /// L: TopLeft, R: TopRight, 1: MiddleInner, 2: MiddleCenter, 3: MiddleOuter,
    /// 4: OuterInner, 5: OuterCenter, 6: OuterOuter
    Button {
        Top,
        MiddleInner,
        MiddleCenter,
        MiddleOuter,
        LowerInner,
        LowerCenter,
        LowerOuter,
    }
    crate::Device::LargeBedroom(crate::large_bedroom::Device::Bed(Device::Gpio));
}

#[derive(
    strum::EnumDiscriminants,
    Clone,
    Copy,
    Debug,
    defmt::Format,
    Serialize,
    Deserialize,
    MaxSize,
    PartialEq,
    Eq,
    Hash,
)]
#[strum_discriminants(derive(Hash))]
pub enum Affector {
    Sps30FanClean,
    MhzZeroPointCalib,
    Nau7802LeftCalib,
    Nau7802RightCalib,
    RgbLed { red: u8, green: u8, blue: u8 },
    ResetNode,
}

impl crate::IsSameAs for Affector {
    fn is_same_as(&self, other: &Self) -> bool {
        #[allow(clippy::match_like_matches_macro)]
        match (self, other) {
            (Affector::Sps30FanClean, Affector::Sps30FanClean) => true,
            (Affector::MhzZeroPointCalib, Affector::MhzZeroPointCalib) => true,
            (Affector::Nau7802LeftCalib, Affector::Nau7802LeftCalib) => true,
            (Affector::Nau7802RightCalib, Affector::Nau7802RightCalib) => true,
            (Affector::RgbLed { .. }, Affector::RgbLed { .. }) => true,
            (Affector::ResetNode, Affector::ResetNode) => true,
            _ => false,
        }
    }
}

impl Affector {
    #[cfg(feature = "alloc")]
    pub fn controls(&mut self) -> Vec<Control<'_>> {
        match self {
            Affector::Sps30FanClean => vec![Control {
                name: "start fan cleaning",
                value: ControlValue::Trigger,
            }],
            Affector::MhzZeroPointCalib => vec![Control {
                name: "calibrate current reading as 400 ppm",
                value: ControlValue::Trigger,
            }],
            Affector::Nau7802LeftCalib => vec![Control {
                name: "things with ac power noise or something",
                value: ControlValue::Trigger,
            }],
            Affector::Nau7802RightCalib => vec![Control {
                name: "things with ac power noise or something",
                value: ControlValue::Trigger,
            }],
            Affector::RgbLed { red, green, blue } => vec![
                Control {
                    name: "red",
                    value: ControlValue::SetNum {
                        valid_range: 0..255,
                        value: *red as usize,
                        setter: Some(Box::new(|input: usize| {
                            *red = input as u8
                        })),
                    },
                },
                Control {
                    name: "green",
                    value: ControlValue::SetNum {
                        valid_range: 0..255,
                        value: *green as usize,
                        setter: Some(Box::new(|input: usize| {
                            *green = input as u8
                        })),
                    },
                },
                Control {
                    name: "blue",
                    value: ControlValue::SetNum {
                        valid_range: 0..255,
                        value: *blue as usize,
                        setter: Some(Box::new(|input: usize| {
                            *blue = input as u8
                        })),
                    },
                },
            ],
            Affector::ResetNode => vec![Control {
                name: "reset the node",
                value: ControlValue::Trigger,
            }],
        }
    }
}

#[cfg(feature = "alloc")]
impl affector::tree::Tree for Affector {
    fn inner(&self) -> affector::tree::Item<'_> {
        let description = match self {
            Affector::Sps30FanClean => "Accelerate the fan to maximum speed for 10 seconds in order to blow out the dust accumulated in the fan",
            Affector::MhzZeroPointCalib => "Set the current co2 value as 400ppm",
            Affector::Nau7802LeftCalib |
            Affector::Nau7802RightCalib =>  "Detect and correct power supply and temperature variations to ADC",
            Affector::RgbLed {..} => "Set color & power of the RGB led at the top of the bed post",
            Affector::ResetNode => "Reset the node, this might fix errors such as I2c getting stuck after Arbitration Error",
        };

        affector::tree::Item::Leaf(affector::Info { description })
    }

    fn branch_id(&self) -> affector::tree::Id {
        AffectorDiscriminants::from(self) as Id
    }
}
