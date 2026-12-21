use crate::Node;

#[derive(Debug, Clone, PartialEq)]
pub enum Room {
    Portable,
    Living,
    EastOffice,
    WestOffice,
    EastBed,
    WestBed,
}

impl Room {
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
}
