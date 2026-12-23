use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::{Device, Specifier};

#[derive(Debug, Clone, Copy, PartialEq, MaxSize, Deserialize, Serialize)]
#[repr(u8)]
pub enum Node {
    WestOfficeDeskButtonPanel = 0,
    WestOfficeDeskSensors = 1,
    IkeaSymfonisk = 2,
    EastBedroomBed = 3,
}

impl Node {
    #[cfg(feature = "alloc")]
    fn devices(&self) -> Vec<SpecifiedDevice> {
        use SpecifiedDevice as SD;
        match self {
            Node::WestOfficeDeskButtonPanel => n_buttons(6),
            Node::WestOfficeDeskSensors => vec![SD::unique(Device::Bme280)],
            Node::IkeaSymfonisk => vec![
                SD::button(Specifier::PlayPause),
                SD::button(Specifier::TrackNext),
                SD::button(Specifier::TrackPrevious),
                SD::button(Specifier::VolumeUp),
                SD::button(Specifier::VolumeDown),
                SD::button(Specifier::Dots1),
                SD::button(Specifier::Dots2),
            ],
            Node::EastBedroomBed => n_buttons(8),
        }
    }

    pub(crate) fn id(&self) -> u8 {
        self.clone() as u8
    }
}

struct SpecifiedDevice {
    device: Device,
    specifier: Option<Specifier>,
}

impl SpecifiedDevice {
    fn unique(device: Device) -> Self {
        Self {
            device,
            specifier: None,
        }
    }

    fn button(specifier: Specifier) -> Self {
        Self {
            device: Device::Button,
            specifier: Some(specifier),
        }
    }
}

#[cfg(feature = "alloc")]
fn n_buttons(number: u8) -> Vec<SpecifiedDevice> {
    (1..=number)
        .into_iter()
        .map(|n| SpecifiedDevice::button(Specifier::Number(n)))
        .collect()
}
