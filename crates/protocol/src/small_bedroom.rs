use core::time::Duration;

use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

#[cfg(feature = "alloc")]
use crate::affector;
use crate::button::Press;

pub mod bed;
pub mod desk;
pub mod portable_button_panel;
pub mod radiator;

crate::button_enum! {
    /// +-----------------------------------------+
    /// | TopLeft    | TopMiddle    | TopRight    |
    /// +-----------------------------------------+
    /// | BottomLeft | BottomMiddle | BottomRight |
    /// +-----------------------------------------+
    ButtonPanel {
        TopLeft,
        TopMiddle,
        TopRight,
        BottomLeft,
        BottomMiddle,
        BottomRight,
    }
    crate::Device::SmallBedroom(crate::small_bedroom::Device::Gpio);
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
)]
#[repr(u8)]
pub enum Reading {
    PortableButtonPanel(portable_button_panel::Reading) = 4,
    ButtonPanel(ButtonPanel) = 0,
    Desk(desk::Reading) = 1,
    Bed(bed::Reading) = 2,
    Radiator(radiator::Reading) = 3,
}

#[cfg(feature = "alloc")]
crate::reading::tree::all_nodes! {Reading; ReadingDiscriminants; ButtonPanel, Desk, Bed, Radiator, PortableButtonPanel}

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
    Bed(bed::Affector),
}

impl Affector {
    #[cfg(feature = "alloc")]
    pub(crate) fn controls(&mut self) -> Vec<affector::Control<'_>> {
        match self {
            Affector::Bed(a) => a.controls(),
        }
    }
}

#[cfg(feature = "alloc")]
affector::tree::all_nodes! {Affector; AffectorDiscriminants; Bed}
