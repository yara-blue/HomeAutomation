use crate::button_enum;
#[cfg(feature = "alloc")]
use crate::reading::tree::{Item, Tree};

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
