crate::button_enum! {
    /// +----------------------------------------------------+
    /// | LL | LM | LR  <desk controls>  RLm | RL | RR | RRm |
    /// +----------------------------------------------------+
    ///
    /// LL   LeftLeft,
    /// LN   LeftMiddle,
    /// LR   LeftRight,
    /// RLm  RightLeftmost,
    /// RL   RightLeft,
    /// RR   RightRight,
    /// RRm  RightRightmost,
    Button {
        LeftLeft,
        LeftMiddle,
        LeftRight,
        RightLeftmost,
        RightLeft,
        RightRight,
        RightRightmost,
    }
    crate::Device::LargeBedroom(super::Device::DeskRight(Device));
}
