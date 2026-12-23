use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::{
    node::Node, press::Press, room::Room, Device, Measurement, Specifier,
};

#[derive(Debug, Clone, PartialEq, MaxSize, Serialize, Deserialize)]
pub struct Reading {
    pub room: Room,
    pub node: Node,
    pub device: Device,
    pub device_specifier: Specifier,
    pub measurement: Measurement,
}

#[cfg(feature = "alloc")]
/// Unique Id for a specific reading (not the value)
#[derive(Debug, Hash, PartialEq, Eq)]
pub struct ReadingId([u8; 5]);

impl Reading {
    pub fn value_mut(&mut self) -> &mut Measurement {
        &mut self.measurement
    }

    #[cfg(feature = "alloc")]
    pub fn id(&self) -> ReadingId {
        ReadingId([
            self.room.id(),
            self.node.id(),
            self.device.id(),
            self.device_specifier.id(),
            self.measurement.id(),
        ])
    }

    pub fn match_button(&self) -> Option<(Specifier, Press)> {
        match self {
            Reading {
                device: Device::Button,
                device_specifier,
                measurement: Measurement::Button(press),
                ..
            } => Some((*device_specifier, *press)),
            _ => None,
        }
    }
}
