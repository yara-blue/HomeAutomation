use core::time::Duration;

use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::{large_bedroom, small_bedroom, Affector, Reading};

#[derive(
    Clone,
    Debug,
    defmt::Format,
    Serialize,
    Deserialize,
    MaxSize,
    PartialEq,
    Eq,
    Hash,
)]
// TODO: make one big enum with all unique devices,
// similar/connected to AffectorValue
pub enum Device {
    Sht31,
    Bme680,
    Max44,
    Mhz14,
    Sps30,
    Nau7802,
    Gpio,
    Bme280,
    Pir,
    Fans,
    IkeaSymfonisk,
}

impl core::fmt::Display for Device {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.info().name)
    }
}

impl Device {
    /// Note the order in which the `affects_readings` occur is the order in which
    /// they will be stored, do not change it!
    #[must_use]
    pub const fn info(&self) -> crate::DeviceInfo {
        let min_sample_interval = Duration::from_secs(5);
        let max_sample_interval = Duration::from_secs(5);
        let temporal_resolution = Duration::from_secs(1);
        match self {
            Device::Sht31 => crate::DeviceInfo {
                name: "Sht31",
                affects_readings: &tree![Reading; Reading::Temperature(0.0), Reading::Humidity(0.0)],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &[],
            },
            Device::Bme680 => crate::DeviceInfo {
                name: "Bme680",
                affects_readings: &tree![Reading;
                    Reading::GassResistance(0.0),
                    Reading::Pressure(0.0)
                ],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &[],
            },
            Device::Max44 => crate::DeviceInfo {
                name: "Max44",
                affects_readings: &tree![Reading; Reading::Brightness(0.0)],
                temporal_resolution: Duration::from_millis(50),
                min_sample_interval: Duration::from_millis(50),
                max_sample_interval,
                affectors: &[],
            },
            Device::Mhz14 => crate::DeviceInfo {
                name: "Mhz14",
                affects_readings: &tree![Reading; Reading::Co2(0)],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &tree!(Affector; Affector::MhzZeroPointCalib),
            },
            Device::Sps30 => crate::DeviceInfo {
                name: "Sps30",
                affects_readings: &tree![Reading;
                    Reading::MassPm1_0(0.0),
                    Reading::MassPm2_5(0.0),
                    Reading::MassPm4_0(0.0),
                    Reading::MassPm10(0.0),
                    Reading::NumberPm0_5(0.0),
                    Reading::NumberPm1_0(0.0),
                    Reading::NumberPm2_5(0.0),
                    Reading::NumberPm4_0(0.0),
                    Reading::NumberPm10(0.0),
                    Reading::TypicalParticleSize(0.0)
                ],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &tree!(Affector; Affector::Sps30FanClean),
            },
            Device::Nau7802 => crate::DeviceInfo {
                name: "Nau7802",
                affects_readings: &tree![Reading; Reading::WeightLeft(0)],
                temporal_resolution: Duration::from_millis(100),
                min_sample_interval: Duration::from_millis(100),
                max_sample_interval,
                affectors: &tree!(Affector; Affector::Nau7802LeftCalib),
            },
            // TODO: may not be buttons?
            Device::Gpio => crate::DeviceInfo {
                affects_readings: &tree![Reading;
                    Reading::Button(Button::Top(Press(0))),
                    Reading::Button(Button::MiddleInner(Press(0))),
                    Reading::Button(Button::MiddleCenter(Press(0))),
                    Reading::Button(Button::MiddleOuter(Press(0))),
                    Reading::Button(Button::LowerInner(Press(0))),
                    Reading::Button(Button::LowerCenter(Press(0))),
                    Reading::Button(Button::LowerOuter(Press(0)))
                ],
                ..crate::DeviceInfo::button_defaults()
            },
            Device::Bme280 => crate::DeviceInfo {
                name: "Bme280",
                affects_readings: &rtree![
                    Reading::Temperature(0.0),
                    Reading::Humidity(0.0),
                    Reading::Pressure(0.0)
                ],
                affectors: &[],
                min_sample_interval: Duration::from_secs(5),
                max_sample_interval: Duration::from_secs(5),
                temporal_resolution: Duration::from_secs(1),
            },
            Device::Pir => crate::DeviceInfo {
                name: "Pir",
                affects_readings: &rtree![Reading::Pir(
                    crate::pir::Status::Unknown
                )],
                ..crate::DeviceInfo::button_defaults()
            },
            Device::Fans => crate::DeviceInfo {
                name: "Fans",
                affects_readings: &tree![Reading; Reading::FanPower(0.0) ],
                temporal_resolution: Duration::from_secs(5), // unknown
                min_sample_interval: Duration::from_secs(5), // unknown
                max_sample_interval: Duration::MAX,
                affectors: &[],
            },

            Device::IkeaSymfonisk => crate::DeviceInfo {
                name: "Ikea Symfonisk",
                affects_readings: &tree![Reading;
                    Reading::PlayPause,
                    Reading::TrackNext,
                    Reading::TrackPrevious,
                    Reading::VolumeUp,
                    Reading::VolumeUpHold,
                    Reading::VolumeDown,
                    Reading::VolumeDownHold,
                    Reading::Dots1InitialPress,
                    Reading::Dots1ShortRelease,
                    Reading::Dots1DoublePress,
                    Reading::Dots1LongPress,
                    Reading::Dots1LongRelease,
                    Reading::Dots2InitialPress,
                    Reading::Dots2ShortRelease,
                    Reading::Dots2DoublePress,
                    Reading::Dots2LongPress,
                    Reading::Dots2LongRelease
                ],
                temporal_resolution: Duration::from_secs(1), // unknown
                min_sample_interval: Duration::from_secs(5), // unknown
                max_sample_interval: Duration::MAX,
                affectors: &[],
            },
        }
    }
}

#[derive(Debug)]
pub struct Info {
    pub name: &'static str,
    pub affects_readings: &'static [Reading],
    pub affectors: &'static [Affector],
    pub min_sample_interval: Duration,
    pub max_sample_interval: Duration,
    pub temporal_resolution: Duration,
}

impl Info {
    pub(crate) const fn button_defaults() -> Self {
        Self {
            name: "Buttons",
            affects_readings: &[],
            temporal_resolution: Duration::from_millis(1),
            min_sample_interval: Duration::from_millis(2),
            max_sample_interval: Duration::MAX,
            affectors: &[],
        }
    }
}
