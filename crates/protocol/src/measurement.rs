use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};
#[cfg(feature = "alloc")]
use std::any::Any;

use crate::pir;
#[cfg(feature = "alloc")]
use crate::Unit;
use crate::{button::Press, IsSameAs};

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
pub(crate) enum Measurement {
    Button(Press) = 0,
    Brightness(f32) = 1,
    Temperature(f32) = 2,
    Humidity(f32) = 3,
    GassResistance(f32) = 4, // In Ohm
    Pressure(f32) = 5,
    /// Parts per million
    Co2(u16) = 6,
    // TODO: fix these repr numbers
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
pub struct ReadingId([u8; 8]);

#[cfg(feature = "alloc")]
impl Measurement {
    #[must_use]
    pub fn range(&self) -> core::ops::RangeInclusive<f32> {
        self.info().range
    }
    #[must_use]
    /// the step between the two closest data-points that are not the same
    pub fn resolution(&self) -> f32 {
        self.info().resolution
    }

    pub fn id(&self) -> ReadingId {
        todo!("redefine when Reading is turned into a struct")
    }

    fn value_mut(&mut self) -> &mut (dyn Any + 'static)
    where
        Self: Sized,
    {
        todo!("redefine without the tree stuff")
    }

    fn name(&self) -> String {
        todo!("redefine without the tree stuff")
    }

    fn info(&self) -> Info {
        match self {
            Measurement::Temperature(val) => Info {
                val: *val,
                // same for device-dependent info
                resolution: 0.01,
                range: -10.0..=45.0,
                unit: Unit::C,
                description: "Temperature",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::Humidity(val) => Info {
                val: *val,
                resolution: 0.008,
                range: 0.0..=100.0,
                unit: Unit::RH,
                description: "Humidity",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            // record air pressure
            // - 1.081hPa (dead sea 430 below normal sea level)
            // - 870hPa (middle of a tornado)
            Measurement::Pressure(val) => Info {
                val: *val,
                range: 87_000.0..=108_100.0,
                resolution: 0.18,
                unit: Unit::Pa,
                description: "Air pressure",
                label_formatter: Box::new(FloatLabelFormatter),
            },

            Measurement::PlayPause
            | Measurement::TrackNext
            | Measurement::TrackPrevious
            | Measurement::VolumeUp
            | Measurement::VolumeUpHold
            | Measurement::VolumeDown
            | Measurement::VolumeDownHold
            | Measurement::Dots1InitialPress
            | Measurement::Dots1ShortRelease
            | Measurement::Dots1DoublePress
            | Measurement::Dots1LongPress
            | Measurement::Dots1LongRelease
            | Measurement::Dots2InitialPress
            | Measurement::Dots2ShortRelease
            | Measurement::Dots2DoublePress
            | Measurement::Dots2LongPress
            | Measurement::Dots2LongRelease => Info {
                val: 1.0, // TODO: This is wrong and should be treated like button
                description: "button",
                range: 0.0..=2.0,
                resolution: 1.0,
                unit: crate::Unit::None,
                label_formatter: Box::new(FloatLabelFormatter),
            },

            Measurement::Brightness(val) => Info {
                val: *val,
                range: 0.0..=188_000.0,
                resolution: 0.045,
                unit: Unit::Lux,
                description: "Brightness",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            // air quality: comp_gas = log(R_gas[ohm]) + 0.04 log(Ohm)/%rh * hum[%rh]
            Measurement::GassResistance(val) => Info {
                val: *val,
                range: 0.0..=1_000_000.0,
                resolution: 1.0,
                unit: Unit::Ohm,
                description: "Gass resistance",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::Co2(val) => Info {
                val: f32::from(*val),
                range: 400.0..=2_000.0,
                resolution: 1.0,
                unit: Unit::Ppm,
                description: "Co2 concentration",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::Weight(val) => Info {
                val: *val as f32,
                range: 0.0..=24.0_f32.exp2(),
                resolution: 1.0,
                unit: Unit::Ohm,
                description: "weight sensor resistance",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::Pir(status) => Info {
                val: *status as u8 as f32,
                description: "Pir motion detector",
                range: 0.0..=2.0,
                resolution: 1.0,
                unit: crate::Unit::None,
                label_formatter: Box::new(crate::pir::PirLabelFormatter),
            },
            Measurement::FanPower(val) => Info {
                val: *val as u8 as f32,
                resolution: 1.0,
                range: 0.0..=100.0,
                unit: Unit::RelativePower,
                description: "Fan power",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::Button(press) => Info {
                val: if press.is_long() { 2.0 } else { 1.0 },
                description: "button",
                range: 0.0..=2.0,
                resolution: 1.0,
                unit: crate::Unit::None,
                label_formatter: Box::new(crate::button::ButtonLabelFormatter),
            },
            Measurement::MassPm1_0(val) => Info {
                val: *val,
                range: 0.0..=1000.0,
                resolution: 0.1,
                unit: Unit::MicrogramPerM3,
                description:
                    "Mass concentration particles between 0.3 to 1.0 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::MassPm2_5(val) => Info {
                val: *val,
                range: 0.0..=1000.0,
                resolution: 0.1,
                unit: Unit::MicrogramPerM3,
                description:
                    "Mass concentration particles between 0.3 to 2.5 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::MassPm4_0(val) => Info {
                val: *val,
                range: 0.0..=1000.0,
                resolution: 0.1,
                unit: Unit::MicrogramPerM3,
                description:
                    "Mass concentration particles between 0.3 to 4.0 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::MassPm10(val) => Info {
                val: *val,
                range: 0.0..=1000.0,
                resolution: 0.1,
                unit: Unit::MicrogramPerM3,
                description:
                    "Mass concentration particles between 0.3 to 10.0 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::NumberPm0_5(val) => Info {
                val: *val,
                range: 0.0..=3000.0,
                resolution: 0.1,
                unit: Unit::NumberPerCm3,
                description: "Concentration of particles between 0.3 to 0.5 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::NumberPm1_0(val) => Info {
                val: *val,
                range: 0.0..=3000.0,
                resolution: 0.1,
                unit: Unit::NumberPerCm3,
                description: "Concentration of particles between 0.3 to 1.0 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::NumberPm2_5(val) => Info {
                val: *val,
                range: 0.0..=3000.0,
                resolution: 0.1,
                unit: Unit::NumberPerCm3,
                description: "Concentration of particles between 0.3 to 2.5 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::NumberPm4_0(val) => Info {
                val: *val,
                range: 0.0..=3000.0,
                resolution: 0.1,
                unit: Unit::NumberPerCm3,
                description: "Concentration of particles between 0.3 to 4.0 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::NumberPm10(val) => Info {
                val: *val,
                range: 0.0..=3000.0,
                resolution: 0.1,
                unit: Unit::NumberPerCm3,
                description:
                    "Concentration of particles between 0.3 to 10.5 μm",
                label_formatter: Box::new(FloatLabelFormatter),
            },
            Measurement::TypicalParticleSize(val) => Info {
                val: *val,
                range: 0.0..=10_000.0,
                resolution: 0.5,
                unit: Unit::NanoMeter,
                description: "Typical particle size",
                label_formatter: Box::new(FloatLabelFormatter),
            },
        }
    }
}
impl Measurement {
    #[must_use]
    pub fn version() -> u8 {
        0u8
    }
}

impl IsSameAs for Measurement {
    fn is_same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Temperature(_), Self::Temperature(_))
            | (Self::Brightness(_), Self::Brightness(_))
            | (Self::Humidity(_), Self::Humidity(_))
            | (Self::GassResistance(_), Self::GassResistance(_))
            | (Self::Pressure(_), Self::Pressure(_))
            | (Self::Co2(_), Self::Co2(_))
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
            (Self::Button(a), Self::Button(b)) => a == b,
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
    /// smallest step size the data can make
    pub resolution: f32,
    pub range: core::ops::RangeInclusive<f32>,
    pub unit: Unit,
    pub description: &'static str,
    pub label_formatter: Box<dyn LabelFormatter>,
}

#[cfg(feature = "alloc")]
impl Info {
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
