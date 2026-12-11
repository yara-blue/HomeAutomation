use core::time::Duration;

use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

#[cfg(feature = "alloc")]
use crate::reading::tree::{Item, ItemMut, Tree};
#[cfg(feature = "alloc")]
use crate::reading::FloatLabelFormatter;
#[cfg(feature = "alloc")]
use crate::reading::Info;
use crate::shared::{self, impl_is_same_as};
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
    Heating(f32) = 1,
    SetBy(shared::radiator::Source) = 2,
    Setpoint(f32) = 3,
}

impl_is_same_as!{Reading; Temperature, Heating, SetBy, Setpoint}

#[cfg(feature = "alloc")]
impl Tree for Reading {
    fn inner(&self) -> Item<'_> {
        let info = match self {
            Reading::Temperature(val) => Info {
                val: *val,
                device: crate::Device::LargeBedroom(super::Device::Radiator(
                    Device,
                )),
                resolution: 0.01,
                range: -10.0..=45.0,
                unit: Unit::C,
                description: "Temperature",
                branch_id: self.branch_id(),
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Reading::Heating(val) => Info {
                val: *val,
                device: crate::Device::LargeBedroom(super::Device::Radiator(
                    Device,
                )),
                resolution: 1.0,
                range: 0.0..=100.0,
                unit: Unit::RelativePower,
                description: "Heating valve",
                branch_id: self.branch_id(),
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Reading::SetBy(val) => Info {
                val: *val as u8 as f32,
                device: crate::Device::LargeBedroom(super::Device::Radiator(
                    Device,
                )),
                resolution: 1.0,
                range: 0.0..=3.0,
                unit: Unit::None,
                description: "Manual value set",
                branch_id: self.branch_id(),
                label_formatter: Box::new(
                    shared::radiator::SetByLabelFormatter,
                ),
            },
            Reading::Setpoint(val) => Info {
                val: *val,
                device: crate::Device::LargeBedroom(super::Device::Radiator(
                    Device,
                )),
                resolution: 0.5,
                range: 0.0..=30.0,
                unit: Unit::C,
                description: "Set point",
                branch_id: self.branch_id(),
                label_formatter: Box::new(FloatLabelFormatter),
            },
        };

        Item::Leaf(info)
    }
    fn inner_mut(&mut self) -> ItemMut<'_> {
        use crate::reading::tree::field_as_any;

        let value = field_as_any!(self, Temperature, Heating, SetBy, Setpoint);
        ItemMut::Leaf(value)
    }

    fn branch_id(&self) -> crate::reading::tree::Id {
        ReadingDiscriminants::from(self) as crate::reading::tree::Id
    }
}
