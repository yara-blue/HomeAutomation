#[cfg(feature = "alloc")]
use crate::affector;

crate::button_enum! {
    /// |-----------------------------------------|
    /// |    bed            towards wall ^        |
    /// |                   towards headboard  -> |
    /// +-----------------------------------------+
    /// | Left | LeftMiddle | RightMiddle | Right |
    /// +-----------------------------------------+
    Button {
        Left,
        LeftMiddle,
        RightMiddle,
        Right,
    }
    crate::Device::SmallBedroom(crate::small_bedroom::Device::Bed(crate::small_bedroom::bed::Device::Gpio));
}

#[cfg(feature = "alloc")]
impl affector::tree::Tree for Affector {
    fn inner(&self) -> affector::tree::Item<'_> {
        let description = match self {
            Affector::Sps30FanClean => "Accelerate the fan to maximum speed for 10 seconds in order to blow out the dust accumulated in the fan",
            Affector::MhzZeroPointCalib => "Set the current co2 value as 400ppm",
            Affector::Nau7802Calib =>  "Detect and correct power supply and temperature variations to ADC",
            Affector::ResetNode => "Reset the node, this might fix errors such as I2c getting stuck after Arbitration Error",
        };

        affector::tree::Item::Leaf(affector::Info { description })
    }

    fn branch_id(&self) -> affector::tree::Id {
        AffectorDiscriminants::from(self) as Id
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    #[cfg(feature = "alloc")]
    fn test_is_same_as() {
        use crate::IsSameAs;

        assert!(Reading::Co2(5).is_same_as(&Reading::Co2(0)));

        let a = crate::Reading::SmallBedroom(
            crate::small_bedroom::Reading::Bed(Reading::Co2(5)),
        );
        let b = crate::Reading::SmallBedroom(
            crate::small_bedroom::Reading::Bed(Reading::Co2(0)),
        );

        assert!(a.is_same_as(&b));
    }
}
