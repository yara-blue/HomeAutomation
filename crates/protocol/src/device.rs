use core::time::Duration;

use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::{button::Press, Affector, Measurement};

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
    Button,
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
                affects_readings: &[
                    Measurement::Temperature(0.0),
                    Measurement::Humidity(0.0),
                ],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &[],
            },
            Device::Bme680 => crate::DeviceInfo {
                name: "Bme680",
                affects_readings: &[
                    Measurement::GassResistance(0.0),
                    Measurement::Pressure(0.0),
                ],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &[],
            },
            Device::Max44 => crate::DeviceInfo {
                name: "Max44",
                affects_readings: &[Measurement::Brightness(0.0)],
                temporal_resolution: Duration::from_millis(50),
                min_sample_interval: Duration::from_millis(50),
                max_sample_interval,
                affectors: &[],
            },
            Device::Mhz14 => crate::DeviceInfo {
                name: "Mhz14",
                affects_readings: &[Measurement::Co2(0)],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &[Affector::MhzZeroPointCalib],
            },
            Device::Sps30 => crate::DeviceInfo {
                name: "Sps30",
                affects_readings: &[
                    Measurement::MassPm1_0(0.0),
                    Measurement::MassPm2_5(0.0),
                    Measurement::MassPm4_0(0.0),
                    Measurement::MassPm10(0.0),
                    Measurement::NumberPm0_5(0.0),
                    Measurement::NumberPm1_0(0.0),
                    Measurement::NumberPm2_5(0.0),
                    Measurement::NumberPm4_0(0.0),
                    Measurement::NumberPm10(0.0),
                    Measurement::TypicalParticleSize(0.0),
                ],
                temporal_resolution,
                min_sample_interval,
                max_sample_interval,
                affectors: &[Affector::Sps30FanClean],
            },
            Device::Nau7802 => crate::DeviceInfo {
                name: "Nau7802",
                affects_readings: &[Measurement::Weight(0)],
                temporal_resolution: Duration::from_millis(100),
                min_sample_interval: Duration::from_millis(100),
                max_sample_interval,
                affectors: &[Affector::Nau7802Calib],
            },
            // TODO: may not be buttons?
            Device::Button => crate::DeviceInfo {
                affects_readings: &[Measurement::Button(Press(0))],
                ..crate::DeviceInfo::button_defaults()
            },
            Device::Bme280 => crate::DeviceInfo {
                name: "Bme280",
                affects_readings: &[
                    Measurement::Temperature(0.0),
                    Measurement::Humidity(0.0),
                    Measurement::Pressure(0.0),
                ],
                affectors: &[],
                min_sample_interval: Duration::from_secs(5),
                max_sample_interval: Duration::from_secs(5),
                temporal_resolution: Duration::from_secs(1),
            },
            Device::Pir => crate::DeviceInfo {
                name: "Pir",
                affects_readings: &[Measurement::Pir(crate::pir::Status::Unknown)],
                ..crate::DeviceInfo::button_defaults()
            },
            Device::Fans => crate::DeviceInfo {
                name: "Fans",
                affects_readings: &[Measurement::FanPower(0.0)],
                temporal_resolution: Duration::from_secs(5), // unknown
                min_sample_interval: Duration::from_secs(5), // unknown
                max_sample_interval: Duration::MAX,
                affectors: &[],
            },

            Device::IkeaSymfonisk => crate::DeviceInfo {
                name: "Ikea Symfonisk",
                affects_readings: &[
                    Measurement::PlayPause,
                    Measurement::TrackNext,
                    Measurement::TrackPrevious,
                    Measurement::VolumeUp,
                    Measurement::VolumeUpHold,
                    Measurement::VolumeDown,
                    Measurement::VolumeDownHold,
                    Measurement::Dots1InitialPress,
                    Measurement::Dots1ShortRelease,
                    Measurement::Dots1DoublePress,
                    Measurement::Dots1LongPress,
                    Measurement::Dots1LongRelease,
                    Measurement::Dots2InitialPress,
                    Measurement::Dots2ShortRelease,
                    Measurement::Dots2DoublePress,
                    Measurement::Dots2LongPress,
                    Measurement::Dots2LongRelease,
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
    pub affects_readings: &'static [Measurement],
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
