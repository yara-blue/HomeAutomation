#[cfg(feature = "alloc")]
use crate::affector::{self, Control, ControlValue};
use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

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
    FanPower { power: u8 },
    ResetNode,
}

impl crate::IsSameAs for Affector {
    fn is_same_as(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Affector::FanPower { .. }, Affector::FanPower { .. })
                | (Affector::ResetNode, Affector::ResetNode)
        )
    }
}

impl Affector {
    #[cfg(feature = "alloc")]
    pub fn controls(&mut self) -> Vec<Control<'_>> {
        match self {
            Affector::FanPower { power } => vec![Control {
                name: "red",
                value: ControlValue::SetNum {
                    valid_range: 0..100,
                    value: *power as usize,
                    setter: Some(Box::new(|input: usize| *power = input as u8)),
                },
            }],
            Affector::ResetNode => vec![Control {
                name: "reset the node",
                value: ControlValue::Trigger,
            }],
        }
    }
}

#[cfg(feature = "alloc")]
impl affector::tree::Tree for Affector {
    fn inner(&self) -> affector::tree::Item<'_> {
        let description = match self {
            Affector::FanPower { .. } => "Set the power of the fans",
            Affector::ResetNode => "Reset the node, this might fix errors such as I2c getting stuck after Arbitration Error",
        };

        affector::tree::Item::Leaf(affector::Info { description })
    }

    fn branch_id(&self) -> affector::tree::Id {
        AffectorDiscriminants::from(self) as affector::tree::Id
    }
}
