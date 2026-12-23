use crate::controller::Event;
use protocol::{
    small_bedroom::{self, portable_button_panel, radiator},
    Reading,
};

#[derive(Debug)]
pub(super) enum Trigger {
    Event(RelevantEvent),
    ShouldUpdate,
}

#[derive(Debug)]
pub(super) enum RelevantEvent {
    Button(small_bedroom::ButtonPanel),
    PortableButton(portable_button_panel::Reading),
    Wakeup,
    RadiatorOverride,
    Pm2_5(f32),
}

pub(super) fn filter(event: Event) -> Option<RelevantEvent> {
    match event {
        Event::Sensor(Reading::SmallBedroom(
            small_bedroom::Reading::ButtonPanel(button),
        )) => Some(RelevantEvent::Button(button)),
        Event::Sensor(Reading::SmallBedroom(
            small_bedroom::Reading::PortableButtonPanel(button),
        )) => Some(RelevantEvent::PortableButton(button)),
        Event::WakeupSB => Some(RelevantEvent::Wakeup),
        _ => None,
    }
}
