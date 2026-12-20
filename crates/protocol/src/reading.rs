use crate::{node::Node, room::Room, Device, Measurement, Specifier};

// TODO: implement MaxSize, Serialize, Deserialize (check if correct)
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    room: Room,
    node: Node,
    device: Device,
    device_specifier: Specifier,
    measurement: Measurement,
}
