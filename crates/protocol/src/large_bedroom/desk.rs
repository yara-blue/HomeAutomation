use crate::button_enum;
#[cfg(feature = "alloc")]
use crate::reading::tree::{Item, Tree};
#[cfg(feature = "alloc")]
use crate::reading::FloatLabelFormatter;
#[cfg(feature = "alloc")]
use crate::reading::Info;
use crate::shared::impl_is_same_as;
#[cfg(feature = "alloc")]
use crate::Unit;

button_enum! {
    /// No these are not borg, these are buttons on a string of cat5.
    /// They are numbered starting at the farthest from the end
    Button {
        OneOfFour,
        TwoOfFour,
        ThreeOfFour,
        FourOfFour,
        OneOfThree,
        TwoOfThree,
        ThreeOfThree,
    }
    crate::Device::LargeBedroom(crate::large_bedroom::Device::Desk(Device::Gpio));
}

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
            Reading::Humidity(val) => Info {
                val: *val,
                device: Device::Bme280.rooted(),
                resolution: 0.008,
                range: 0.0..=100.0,
                unit: Unit::RH,
                description: "Humidity",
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
            Reading::Button(val) => return Item::Node(val as &dyn Tree),
        };

        Item::Leaf(info)
    }

    fn inner_mut(&mut self) -> crate::reading::tree::ItemMut<'_> {
        use crate::reading::tree::field_as_any;

        let value =
            field_as_any!(self, Temperature, Humidity, Pressure, Button);
        crate::reading::tree::ItemMut::Leaf(value)
    }

    fn branch_id(&self) -> crate::reading::tree::Id {
        ReadingDiscriminants::from(self) as crate::reading::tree::Id
    }
}

impl_is_same_as! {Reading; Temperature, Humidity, Pressure;
(Reading::Button(a), Self::Button(b)) => a.is_same_as(b)}
