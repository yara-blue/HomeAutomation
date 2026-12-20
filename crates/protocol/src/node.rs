use crate::{Device, Specifier};

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    WestOfficeDeskButtonPanel,
    WestOfficeDeskSensors,
}

impl Node {
    fn devices(&self) -> Vec<SpecifiedDevice> {
        use SpecifiedDevice as SD;
        match self {
            Node::WestOfficeDeskButtonPanel => n_buttons(6),
            Node::WestOfficeDeskSensors => vec![SD::unique(Device::Bme280)],
        }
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

fn n_buttons(number: u8) -> Vec<SpecifiedDevice> {
    (1..=number)
        .into_iter()
        .map(|n| SpecifiedDevice::button(Specifier::Number(n)))
        .collect()
}
