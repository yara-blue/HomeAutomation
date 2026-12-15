use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::pir;
use crate::shared;
#[cfg(feature = "alloc")]
use crate::Device;
use crate::IsSameAs;
#[cfg(feature = "alloc")]
use crate::Unit;

#[cfg(feature = "alloc")]
pub mod tree;

#[derive(
    strum::EnumDiscriminants,
    strum::VariantNames,
    Clone,
    Debug,
    defmt::Format,
    Serialize,
    Deserialize,
    MaxSize,
    PartialEq,
)]
#[strum_discriminants(derive(Hash))]
#[repr(u8)]
// TODO: change to be a struct of room + node + sensor reading
// connect to Device enum
pub enum Reading {
    Button(Button) = 0,
    Brightness(f32) = 1,
    Temperature(f32) = 2,
    Humidity(f32) = 3,
    GassResistance(f32) = 4, // In Ohm
    Pressure(f32) = 5,
    /// Parts per million
    Co2(u16) = 6,
    /// Weight on the left side of the bed
    WeightLeft(u32) = 7,
    /// Weight on the right side of the bed
    WeightRight(u32) = 8,
    /// Mass Concentration PM1.0 \[μg/m³\]
    MassPm1_0(f32) = 9,
    /// Mass Concentration PM2.5 \[μg/m³\]
    MassPm2_5(f32) = 10,
    /// Mass Concentration PM4.0 \[μg/m³\]
    MassPm4_0(f32) = 11,
    /// Mass Concentration PM10 \[μg/m³\]
    MassPm10(f32) = 12,
    /// Number Concentration PM0.5 \[#/cm³\]
    NumberPm0_5(f32) = 13,
    /// Number Concentration PM1.0 \[#/cm³\]
    NumberPm1_0(f32) = 14,
    /// Number Concentration PM2.5 \[#/cm³\]
    NumberPm2_5(f32) = 15,
    /// Number Concentration PM4.0 \[#/cm³\]
    NumberPm4_0(f32) = 16,
    /// Number Concentration PM10 \[#/cm³\]
    NumberPm10(f32) = 17,
    /// Typical Particle Size8 \[μm\]
    TypicalParticleSize(f32) = 18,
    Pir(pir::Status) = 19,
    // Radiator
    Heating(f32) = 20,
    SetBy(shared::radiator::Source) = 21,
    Setpoint(f32) = 22,
    // Airbox
    FanPower(f32) = 23,
    // Ikea symfonisk
    PlayPause,
    TrackNext,
    TrackPrevious,
    VolumeUp,
    VolumeUpHold,
    VolumeDown,
    VolumeDownHold,
    Dots1InitialPress,
    Dots1ShortRelease,
    Dots1DoublePress,
    Dots1LongPress,
    Dots1LongRelease,
    Dots2InitialPress,
    Dots2ShortRelease,
    Dots2DoublePress,
    Dots2LongPress,
    Dots2LongRelease,
    /// Weight on the bed
    Weight(u32),
}

#[cfg(feature = "alloc")]
/// Unique Id for a specific reading (not the value)
#[derive(Debug, Hash, PartialEq, Eq)]
pub struct ReadingId([tree::Id; 8]);

#[cfg(feature = "alloc")]
impl Reading {
    #[must_use]
    pub fn from_same_device(&self) -> &'static [Reading] {
        use tree::Tree;
        self.info().from_same_device()
    }
    #[must_use]
    pub fn range(&self) -> core::ops::RangeInclusive<f32> {
        use tree::Tree;
        self.info().range
    }
    #[must_use]
    /// the step between the two closest data-points that are not the same
    pub fn resolution(&self) -> f32 {
        use tree::Tree;
        self.info().resolution
    }
    #[must_use]
    pub fn device(&self) -> Device {
        use tree::Tree;
        self.info().device
    }
    // This means the enum can not go deeper then 8
    // but that seems reasonable
    pub fn id(&self) -> ReadingId {
        use crate::reading::tree::Tree;

        let mut current = self as &dyn Tree;
        let mut res = [0; 8];
        for i in 0.. {
            *res.get_mut(i)
                .expect("Reading tree should not go deeper then 8") =
                current.branch_id();
            match current.inner() {
                tree::Item::Node(node) => current = node,
                tree::Item::Leaf(info) => {
                    *res.get_mut(i + 1)
                        .expect("Reading tree should not go deeper then 8") =
                        info.branch_id;
                    break;
                }
            }
        }

        ReadingId(res)
    }

    fn info() {
        // TODO: fill from Tree impls
    }
}
impl Reading {
    #[must_use]
    pub fn version() -> u8 {
        0u8
    }
}

impl IsSameAs for Reading {
    fn is_same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Temperature(_), Self::Temperature(_))
            | (Self::Brightness(_), Self::Brightness(_))
            | (Self::Temperature(_), Self::Temperature(_))
            | (Self::Humidity(_), Self::Humidity(_))
            | (Self::GassResistance(_), Self::GassResistance(_))
            | (Self::Pressure(_), Self::Pressure(_))
            | (Self::Co2(_), Self::Co2(_))
            | (Self::WeightLeft(_), Self::WeightLeft(_))
            | (Self::WeightRight(_), Self::WeightRight(_))
            | (Self::MassPm1_0(_), Self::MassPm1_0(_))
            | (Self::MassPm2_5(_), Self::MassPm2_5(_))
            | (Self::MassPm4_0(_), Self::MassPm4_0(_))
            | (Self::MassPm10(_), Self::MassPm10(_))
            | (Self::NumberPm0_5(_), Self::NumberPm0_5(_))
            | (Self::NumberPm1_0(_), Self::NumberPm1_0(_))
            | (Self::NumberPm2_5(_), Self::NumberPm2_5(_))
            | (Self::NumberPm4_0(_), Self::NumberPm4_0(_))
            | (Self::NumberPm10(_), Self::NumberPm10(_))
            | (Self::TypicalParticleSize(_), Self::TypicalParticleSize(_))
            | (Self::Pir(_), Self::Pir(_))
            | (Self::Heating(_), Self::Heating(_))
            | (Self::SetBy(_), Self::SetBy(_))
            | (Self::Setpoint(_), Self::Setpoint(_))
            | (Self::FanPower(_), Self::FanPower(_))
            | (Self::PlayPause, Self::PlayPause)
            | (Self::TrackNext, Self::TrackNext)
            | (Self::TrackPrevious, Self::TrackPrevious)
            | (Self::VolumeUp, Self::VolumeUp)
            | (Self::VolumeUpHold, Self::VolumeUpHold)
            | (Self::VolumeDown, Self::VolumeDown)
            | (Self::VolumeDownHold, Self::VolumeDownHold)
            | (Self::Dots1InitialPress, Self::Dots1InitialPress)
            | (Self::Dots1ShortRelease, Self::Dots1ShortRelease)
            | (Self::Dots1DoublePress, Self::Dots1DoublePress)
            | (Self::Dots1LongPress, Self::Dots1LongPress)
            | (Self::Dots1LongRelease, Self::Dots1LongRelease)
            | (Self::Dots2InitialPress, Self::Dots2InitialPress)
            | (Self::Dots2ShortRelease, Self::Dots2ShortRelease)
            | (Self::Dots2DoublePress, Self::Dots2DoublePress)
            | (Self::Dots2LongPress, Self::Dots2LongPress)
            | (Self::Dots2LongRelease, Self::Dots2LongRelease)
            | (Self::Weight(_), Self::Weight(_)) => true,
            (Self::Button(a), Self::Button(b)) => a.is_same_as(b),
            _ => false,
        }
    }
}

// todo make axis fixed for some info's?
pub enum LabelPositions {
    Flexible,
    Fixed(&'static [f64]),
}

#[cfg(feature = "alloc")]
pub trait LabelFormatter: core::fmt::Debug {
    fn format(&self, value: f64, info: &Info) -> String;
    fn box_clone(&self) -> Box<dyn LabelFormatter>;
    fn positions(&self) -> LabelPositions {
        LabelPositions::Flexible
    }
}

#[cfg(feature = "alloc")]
impl Clone for Box<dyn LabelFormatter> {
    fn clone(&self) -> Self {
        self.box_clone()
    }
}

#[cfg(feature = "alloc")]
#[derive(Debug)]
pub struct FloatLabelFormatter;

#[cfg(feature = "alloc")]
impl LabelFormatter for FloatLabelFormatter {
    fn format(&self, value: f64, info: &Info) -> String {
        format!("{0:.1$}", value, info.precision())
    }
    fn box_clone(&self) -> Box<dyn LabelFormatter> {
        Box::new(Self)
    }
}

#[cfg(feature = "alloc")]
#[derive(Debug, Clone)]
pub struct Info {
    pub val: f32,
    pub device: Device,
    /// smallest step size the data can make
    pub resolution: f32,
    pub range: core::ops::RangeInclusive<f32>,
    pub unit: Unit,
    pub description: &'static str,
    pub branch_id: u8,
    pub label_formatter: Box<dyn LabelFormatter>,
}

#[cfg(feature = "alloc")]
impl Info {
    #[must_use]
    pub fn from_same_device(&self) -> &'static [Reading] {
        self.device.info().affects_readings
    }

    /// useful for printing/formatting floats
    /// # Example
    /// ```rust
    /// use protocol::Reading;
    /// use protocol::large_bedroom;
    /// use protocol::large_bedroom::desk;
    /// use protocol::reading::tree::Tree;
    ///
    /// let reading =
    /// Reading::LargeBedroom(large_bedroom::Reading::Desk(desk::Reading::Temperature(22.428124)));
    ///
    /// let info = reading.info();
    /// let printed = format!("{0:.1$}", info.val, info.precision());
    /// assert_eq!(printed, "22.43");
    /// ```
    #[must_use]
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    pub fn precision(&self) -> usize {
        if self.resolution > 1.0 {
            0
        } else {
            self.resolution.log10().abs() as usize
        }
    }
}

#[cfg(feature = "alloc")]
tree::all_nodes! {Reading; ReadingDiscriminants; LargeBedroom, SmallBedroom}
