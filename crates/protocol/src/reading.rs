use crate::{node::Node, room::Room, Device, Measurement};

pub struct Reading {
    room: Room,
    node: Node,
    device: Device,
    measurement: Measurement,
}
