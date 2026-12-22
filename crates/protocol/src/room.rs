use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

#[cfg(feature = "alloc")]
use crate::Node;

#[derive(Debug, Clone, Copy, PartialEq, MaxSize, Deserialize, Serialize)]
#[repr(u8)]
pub enum Room {
    Portable = 0,
    Living = 1,
    EastOffice = 2,
    WestOffice = 3,
    EastBed = 4,
    WestBed = 5,
}

impl Room {
    #[cfg(feature = "alloc")]
    fn nodes(&self) -> Vec<Node> {
        match self {
            Room::Portable => vec![Node::IkeaSymfonisk],
            Room::Living => vec![],
            Room::EastOffice => vec![],
            Room::WestOffice => {
                vec![
                    Node::WestOfficeDeskButtonPanel,
                    Node::WestOfficeDeskSensors,
                ]
            }
            Room::EastBed => vec![],
            Room::WestBed => vec![],
        }
    }

    pub(crate) fn id(&self) -> u8 {
        self.clone() as u8
    }
}
