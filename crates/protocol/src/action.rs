#[cfg(feature = "alloc")]
use core::ops::Range;

use postcard::accumulator::{CobsAccumulator, FeedResult};
use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::msg::cobs_overhead;
use crate::{DecodeMsgError, Device, Node, Room, Specifier};

#[cfg(feature = "alloc")]
/// Unique Id for a specific action (not the affector)
#[derive(Debug, Hash, PartialEq, Eq)]
pub struct ActionId([u8; 5]);

// TODO: deduplicate with Reading (Location, Measurement/Affector?)
#[derive(Debug, Clone, PartialEq, MaxSize, Serialize, Deserialize)]
pub struct Action {
    pub room: Room,
    pub node: Node,
    pub device: Device,
    pub device_specifier: Specifier,
    pub affector: Affector,
}

impl Action {
    pub const ENCODED_SIZE: usize =
        Action::POSTCARD_MAX_SIZE + cobs_overhead(Affector::POSTCARD_MAX_SIZE);

    #[cfg(feature = "alloc")]
    pub fn id(&self) -> ActionId {
        ActionId([
            self.room.id(),
            self.node.id(),
            self.device.id(),
            self.device_specifier.id(),
            self.affector.id(),
        ])
    }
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
    Eq,
    Hash,
)]
#[strum_discriminants(derive(Hash))]
#[repr(u8)]
pub enum Affector {
    Sps30FanClean = 0,
    MhzZeroPointCalib = 1,
    Nau7802Calib = 2,
    RgbLed { red: u8, green: u8, blue: u8 } = 3,
    FanPower { power: u8 } = 4,
    ResetNode = 5,
}

#[cfg(feature = "alloc")]
#[derive(Debug, Clone)]
pub struct Info {
    pub description: &'static str,
}

#[cfg(feature = "alloc")]
pub enum ControlValue<'a> {
    Trigger,
    /// If you need floats just map this to a float
    /// in the affector device like: `range = range/x + y`
    SetNum {
        valid_range: Range<u64>,
        /// FnOnce such that value does become outdated
        setter: Option<Box<dyn FnOnce(usize) + 'a>>,
        value: usize,
    },
}

#[cfg(feature = "alloc")]
pub struct Control<'a> {
    pub name: &'static str,
    pub value: ControlValue<'a>,
}

impl Action {
    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        postcard::to_allocvec_cobs(self).expect("Encoding should not fail")
    }

    pub fn decode(mut bytes: impl AsMut<[u8]>) -> Result<Self, DecodeMsgError> {
        postcard::from_bytes_cobs(bytes.as_mut())
            .map_err(DecodeMsgError::CorruptEncoding)
    }

    #[cfg(feature = "alloc")]
    fn name(&self) -> String {
        todo!("redefine without the tree stuff")
    }
}

impl Affector {
    #[cfg(feature = "alloc")]
    pub fn controls(&mut self) -> Vec<Control<'_>> {
        match self {
            Affector::Sps30FanClean => vec![Control {
                name: "start fan cleaning",
                value: ControlValue::Trigger,
            }],
            Affector::MhzZeroPointCalib => vec![Control {
                name: "calibrate current reading as 400 ppm",
                value: ControlValue::Trigger,
            }],
            Affector::Nau7802Calib => vec![Control {
                name: "things with ac power noise or something",
                value: ControlValue::Trigger,
            }],
            Affector::RgbLed { red, green, blue } => vec![
                Control {
                    name: "red",
                    value: ControlValue::SetNum {
                        valid_range: 0..255,
                        value: *red as usize,
                        setter: Some(Box::new(|input: usize| {
                            *red = input as u8
                        })),
                    },
                },
                Control {
                    name: "green",
                    value: ControlValue::SetNum {
                        valid_range: 0..255,
                        value: *green as usize,
                        setter: Some(Box::new(|input: usize| {
                            *green = input as u8
                        })),
                    },
                },
                Control {
                    name: "blue",
                    value: ControlValue::SetNum {
                        valid_range: 0..255,
                        value: *blue as usize,
                        setter: Some(Box::new(|input: usize| {
                            *blue = input as u8
                        })),
                    },
                },
            ],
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

    #[cfg(feature = "alloc")]
    fn info(&self) -> Info {
        let description = match self {
            Affector::Sps30FanClean => "Accelerate the fan to maximum speed for 10 seconds in order to blow out the dust accumulated in the fan",
            Affector::MhzZeroPointCalib => "Set the current co2 value as 400ppm",
            Affector::Nau7802Calib =>  "Detect and correct power supply and temperature variations to ADC",
            Affector::RgbLed {..} => "Set color & power of the RGB led at the top of the bed post",
            Affector::FanPower { .. } => "Set the power of the fans",
            Affector::ResetNode => "Reset the node, this might fix errors such as I2c getting stuck after Arbitration Error",
        };

        Info { description }
    }

    pub fn id(&self) -> u8 {
        AffectorDiscriminants::from(self) as u8
    }
}

pub struct Decoder {
    cobs_buf: CobsAccumulator<{ 2 * Action::ENCODED_SIZE }>,
}

impl Default for Decoder {
    fn default() -> Self {
        Self {
            cobs_buf: CobsAccumulator::new(),
        }
    }
}

#[derive(Debug, defmt::Format)]
pub struct DeserializeError;

impl Decoder {
    /// If this returns Some(_, remaining) move the remaining into it again
    pub fn feed<'a>(
        &mut self,
        read_bytes: &'a [u8],
    ) -> Result<Option<(Action, &'a [u8])>, DeserializeError> {
        let mut window = read_bytes;
        while !window.is_empty() {
            window = match self.cobs_buf.feed::<Action>(read_bytes) {
                FeedResult::Consumed => break,
                FeedResult::OverFull(new_window) => new_window,
                FeedResult::DeserError(_) => return Err(DeserializeError),
                FeedResult::Success { data, remaining } => {
                    return Ok(Some((data, remaining)))
                }
            }
        }
        Ok(None)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListMessage<const MAX_ITEMS: usize> {
    pub values: heapless::Vec<Action, MAX_ITEMS>,
    pub version: u8,
}

// TODO: impl for Action instead
impl<const MAX_ITEMS: usize> ListMessage<MAX_ITEMS> {
    /// +2 is for the version
    /// +4 covers the length of the heapless list
    pub const HALF_ENCODED_SIZE: usize =
        (MAX_ITEMS * Action::POSTCARD_MAX_SIZE + 2 + 4);
    /// cobs and postcard encoded
    pub const ENCODED_SIZE: usize =
        Self::HALF_ENCODED_SIZE + cobs_overhead(Self::HALF_ENCODED_SIZE);

    #[cfg(feature = "alloc")]
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        postcard::to_allocvec_cobs(self).expect("Encoding should not fail")
    }

    /// Buffer should be at least `Self::ENCODED_SIZE` long. The returned slice contains
    /// the serialized data. It can be shorter then the input buffer.
    #[must_use]
    pub fn encode_slice<'a>(&self, buf: &'a mut [u8]) -> &'a mut [u8] {
        postcard::to_slice_cobs(self, buf).expect("Encoding should not fail")
    }

    #[must_use]
    pub fn empty() -> Self {
        Self {
            values: heapless::Vec::new(),
            version: 1,
        }
    }

    pub fn decode(mut bytes: impl AsMut<[u8]>) -> Result<Self, DecodeMsgError> {
        postcard::from_bytes_cobs(bytes.as_mut())
            .map_err(DecodeMsgError::CorruptEncoding)
    }
}

// TODO: update
#[cfg(all(test, feature = "alloc"))]
mod test {
    use super::*;
    use large_bedroom::bed;

    #[test]
    fn decoder_decodes_encoded() {
        let test_affector = Affector::LargeBedroom(
            large_bedroom::Affector::Bed(bed::Affector::RgbLed {
                red: 0,
                green: 5,
                blue: 0,
            }),
        );

        let encoded = test_affector.encode();
        let mut encoded_copy = encoded.clone();
        let decoded: Affector =
            postcard::from_bytes_cobs(encoded_copy.as_mut_slice()).unwrap();
        assert_eq!(decoded, test_affector);

        let mut decoder = Decoder::default();

        decoder.feed(&encoded).unwrap();
        let res = decoder.feed(&encoded).unwrap();

        let empty_slice = [].as_slice();
        assert_eq!(res, Some((test_affector, empty_slice)));
    }
}
