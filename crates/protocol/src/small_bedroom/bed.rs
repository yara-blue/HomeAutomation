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
