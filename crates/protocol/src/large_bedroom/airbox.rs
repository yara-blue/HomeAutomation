use core::time::Duration;

#[cfg(feature = "alloc")]
use crate::affector::{self, Control, ControlValue};
use crate::button::Press;
use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

#[cfg(feature = "alloc")]
use crate::reading::tree::{Item, ItemMut, Tree};
#[cfg(feature = "alloc")]
use crate::reading::FloatLabelFormatter;
#[cfg(feature = "alloc")]
use crate::reading::Info;
use crate::shared::impl_is_same_as;
#[cfg(feature = "alloc")]
use crate::Unit;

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
)]
#[strum_discriminants(derive(Hash))]
#[repr(u8)]
pub enum Reading {
    Temperature(f32) = 0,
    Pressure(f32) = 1,
    FanPower(f32) = 2,
    Button(Press) = 3,
}

impl_is_same_as! {Reading; Temperature, Pressure, FanPower, Button}

#[cfg(feature = "alloc")]
impl Tree for Reading {
    fn inner(&self) -> Item<'_> {
        let info = match self {
            Reading::Temperature(val) => Info {
                val: *val,
                device: Device::Bme280.rooted(),
                resolution: 0.01,
                range: -10.0..=45.0,
                unit: Unit::C,
                description: "Temperature",
                branch_id: self.branch_id(),
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Reading::Pressure(val) => Info {
                val: *val,
                device: Device::Bme280.rooted(),
                range: 87_000.0..=108_100.0,
                resolution: 0.18,
                unit: Unit::Pa,
                description: "Air pressure",
                branch_id: self.branch_id(),
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Reading::FanPower(val) => Info {
                val: *val as u8 as f32,
                device: crate::Device::LargeBedroom(super::Device::Airbox(
                    Device::Fans,
                )),
                resolution: 1.0,
                range: 0.0..=100.0,
                unit: Unit::RelativePower,
                description: "Fan power",
                branch_id: self.branch_id(),
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Reading::Button(press) => Info {
                val: if press.is_long() { 2.0 } else { 1.0 },
                device: crate::Device::LargeBedroom(super::Device::Airbox(
                    Device::Gpio,
                )),
                description: "button",
                range: 0.0..=2.0,
                resolution: 1.0,
                unit: crate::Unit::None,
                branch_id: self.branch_id(),
                label_formatter: Box::new(crate::button::ButtonLabelFormatter),
            },
        };
        Item::Leaf(info)
    }

    fn inner_mut(&mut self) -> ItemMut<'_> {
        use crate::reading::tree::field_as_any;

        let value =
            field_as_any!(self, Temperature, Pressure, FanPower, Button);
        ItemMut::Leaf(value)
    }

    fn branch_id(&self) -> crate::reading::tree::Id {
        ReadingDiscriminants::from(self) as crate::reading::tree::Id
    }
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
    FanPower { power: u8 },
    ResetNode,
}

impl crate::IsSameAs for Affector {
    fn is_same_as(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Affector::FanPower { .. }, Affector::FanPower { .. })
                | (Affector::ResetNode, Affector::ResetNode)
        )
    }
}

impl Affector {
    #[cfg(feature = "alloc")]
    pub fn controls(&mut self) -> Vec<Control<'_>> {
        match self {
            Affector::FanPower { power } => vec![Control {
                name: "red",
                value: ControlValue::SetNum {
                    valid_range: 0..100,
                    value: *power as usize,
                    setter: Some(Box::new(|input: usize| *power = input as u8)),
                },
            }],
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
            Affector::FanPower { .. } => "Set the power of the fans",
            Affector::ResetNode => "Reset the node, this might fix errors such as I2c getting stuck after Arbitration Error",
        };

        affector::tree::Item::Leaf(affector::Info { description })
    }

    fn branch_id(&self) -> affector::tree::Id {
        AffectorDiscriminants::from(self) as affector::tree::Id
    }
}
