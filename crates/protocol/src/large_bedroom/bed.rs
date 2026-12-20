#[cfg(feature = "alloc")]
use crate::affector;
use crate::button_enum;
#[cfg(feature = "alloc")]
use crate::reading::tree::{Id, Item, ItemMut, Tree};

button_enum! {
    /// All button are on the headboard of the bed. As seen from the foot of the
    /// bed it looks like this:
    ///
    /// LR----------------------------|
    /// |--------------|--------------|
    /// |-----------321|123-----------|
    /// |654-----------|-----------456|
    ///
    /// Legend:
    /// L: TopLeft, R: TopRight, 1: MiddleInner, 2: MiddleCenter, 3: MiddleOuter,
    /// 4: OuterInner, 5: OuterCenter, 6: OuterOuter
    Button {
        Top,
        MiddleInner,
        MiddleCenter,
        MiddleOuter,
        LowerInner,
        LowerCenter,
        LowerOuter,
    }
    crate::Device::LargeBedroom(crate::large_bedroom::Device::Bed(Device::Gpio));
}

#[cfg(feature = "alloc")]
impl affector::tree::Tree for Affector {
    fn inner(&self) -> affector::tree::Item<'_> {
        let description = match self {
            Affector::Sps30FanClean => "Accelerate the fan to maximum speed for 10 seconds in order to blow out the dust accumulated in the fan",
            Affector::MhzZeroPointCalib => "Set the current co2 value as 400ppm",
            Affector::Nau7802LeftCalib |
            Affector::Nau7802RightCalib =>  "Detect and correct power supply and temperature variations to ADC",
            Affector::RgbLed {..} => "Set color & power of the RGB led at the top of the bed post",
            Affector::ResetNode => "Reset the node, this might fix errors such as I2c getting stuck after Arbitration Error",
        };

        affector::tree::Item::Leaf(affector::Info { description })
    }

    fn branch_id(&self) -> affector::tree::Id {
        AffectorDiscriminants::from(self) as Id
    }
}
