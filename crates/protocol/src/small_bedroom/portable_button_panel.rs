#[cfg(feature = "alloc")]
use crate::reading::tree::{Item, Tree};
#[cfg(feature = "alloc")]
use crate::reading::FloatLabelFormatter;
use crate::IsSameAs;

#[cfg(feature = "alloc")]
impl Tree for Reading {
    fn inner(&self) -> Item<'_> {
        let info = crate::reading::Info {
            val: 1.0, // This is wrong and should be treated like button
            device: crate::Device::SmallBedroom(
                super::Device::PortableButtonPanel(Device),
            ),
            description: "button",
            range: 0.0..=2.0,
            resolution: 1.0,
            unit: crate::Unit::None,
            branch_id: self.branch_id(),
            label_formatter: Box::new(FloatLabelFormatter),
        };

        Item::Leaf(info)
    }

    fn inner_mut(&mut self) -> crate::reading::tree::ItemMut<'_> {
        crate::reading::tree::ItemMut::Leaf(self)
    }

    fn name(&self) -> String {
        let dbg_repr = format!("{self:?}");
        dbg_repr
    }

    fn branch_id(&self) -> crate::reading::tree::Id {
        ReadingDiscriminants::from(self) as crate::reading::tree::Id
    }
}

impl IsSameAs for Reading {
    fn is_same_as(&self, other: &Self) -> bool {
        self.eq(other)
    }
}
