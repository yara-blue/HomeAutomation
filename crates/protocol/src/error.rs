use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

use crate::Device;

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
    Eq,
)]
pub enum Error {
    Running(SensorError),
    Setup(SensorError),
    SetupTimedOut(Device),
    Timeout(Device),
}

impl Error {
    #[must_use]
    pub fn device(&self) -> Device {
        match self {
            Self::Running(sensor_err) | Self::Setup(sensor_err) => {
                sensor_err.device()
            }
            Self::SetupTimedOut(device) | Self::Timeout(device) => {
                device.clone()
            }
        }
    }

    #[must_use]
    pub const fn max_size() -> usize {
        Self::POSTCARD_MAX_SIZE
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Running(e) => {
                write!(f, "{} ran into error: {e}", e.device())
            }
            Error::Setup(e) => {
                write!(f, "{} errored during setup: {e}", e.device())
            }
            Error::SetupTimedOut(d) => write!(f, "{d} timed out during setup"),
            Error::Timeout(d) => write!(f, "{d} timed out while running"),
        }
    }
}

#[derive(
    Clone, Debug, defmt::Format, Serialize, Deserialize, Eq, PartialEq,
)]
pub enum SensorError {
    Sht31(heapless::String<200>),
    Bme680(heapless::String<200>),
    Max44(heapless::String<200>),
    Mhz14(heapless::String<200>),
    Sps30(heapless::String<200>),
    Button(heapless::String<200>),
    // TODO: distinguish left and right somewhere else
    Nau7802(heapless::String<200>),
    BmeError(heapless::String<200>),
    Gpio(heapless::String<200>),
    Pwm(heapless::String<200>),
}

impl core::fmt::Display for SensorError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SensorError::Sht31(e)
            | SensorError::Bme680(e)
            | SensorError::Max44(e)
            | SensorError::Mhz14(e)
            | SensorError::Sps30(e)
            | SensorError::Button(e)
            | SensorError::Nau7802(e)
            | SensorError::BmeError(e)
            | SensorError::Gpio(e)
            // TODO: get device name in here
            | SensorError::Pwm(e) => write!(f, "{e}"),
        }
    }
}

impl MaxSize for SensorError {
    const POSTCARD_MAX_SIZE: usize = 201;
}

impl SensorError {
    #[must_use]
    pub fn device(&self) -> Device {
        match self {
            SensorError::Sht31(_) => Device::Sht31,
            SensorError::Bme680(_) => Device::Bme680,
            SensorError::Max44(_) => Device::Max44,
            SensorError::Mhz14(_) => Device::Mhz14,
            SensorError::Sps30(_) => Device::Sps30,
            SensorError::Button(_) => Device::Gpio,
            SensorError::Nau7802(_) => Device::Nau7802Right,
            SensorError::BmeError(_) => Device::Bme280,
            SensorError::Gpio(_) => Device::Gpio,
            // TODO: was this for large_bedroom airbox, seems wrong
            SensorError::Pwm(_) => Device::Bme280,
        }
    }
}
