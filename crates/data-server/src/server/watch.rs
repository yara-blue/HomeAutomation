use crate::api::subscriber::SubMessage;
use std::time::Duration;

use super::{AffectorRegistar, Event};
use protocol::affector::Action;
use protocol::{Affector, Reading};
use tokio::sync::mpsc;
use tokio::time::{timeout_at, Instant};
use tracing::warn;

const CHECK_INTERVAL: Duration = Duration::from_secs(5);
const MIN_RESET_INTERVAL: Duration = Duration::from_secs(600);

#[derive(Default)]
struct LastSeen {
    map: Vec<(Reading, Instant)>,
    last_reset: Vec<(Action, Instant)>,
}

impl LastSeen {
    fn update(&mut self, reading: Reading) {
        if let Some((_, time)) =
            self.map.iter_mut().find(|(r, _)| r.id() == reading.id())
        {
            *time = Instant::now();
        } else {
            self.map.push((reading, Instant::now()));
        }
    }

    fn mark_reset(&mut self, action: Action) {
        if let Some((_, last)) = self
            .last_reset
            .iter_mut()
            .find(|(a, _)| a.id() == action.id())
        {
            *last = Instant::now();
        } else {
            self.last_reset.push((action, Instant::now()));
        }
    }

    fn check_and_bite(&mut self, registar: &AffectorRegistar) {
        let to_reset = self.map.iter().filter(|(reading, last_seen)| {
            let max_interval = reading.device.info().max_sample_interval;
            last_seen.elapsed() > max_interval.saturating_mul(10)
        });

        let mut reset_commands: Vec<_> = to_reset
            .map(|(reading, _)| {
                (
                    reading,
                    Action {
                        room: reading.room,
                        node: reading.node,
                        device: reading.device,
                        device_specifier: reading.device_specifier,
                        affector: Affector::ResetNode,
                    },
                )
            })
            .filter(|(_, reset_cmd)| {
                let last_reset = self
                    .last_reset
                    .iter()
                    .find(|(a, _)| a.id() == reset_cmd.id())
                    .map(|(_, at)| at)
                    .copied();
                !last_reset.is_some_and(|last_reset| {
                    last_reset.elapsed() > MIN_RESET_INTERVAL
                })
            })
            .map(|(reading, reset_cmd)| (reading.clone(), reset_cmd))
            .collect();
        reset_commands.dedup_by(|(_, a), (_, b)| a.id() == b.id());

        for (reading, cmd) in reset_commands {
            warn!("resetting node with problematic reading: {reading:?}, using: {cmd:?}");
            if registar.activate(cmd).is_ok() {
                self.mark_reset(cmd);
            }
        }
    }
}

pub async fn node_watchdog(
    registar: AffectorRegistar,
    sub_tx: &mpsc::Sender<Event>,
) -> ! {
    let (tx, mut rx) = mpsc::channel(128);
    sub_tx
        .send(Event::NewSub { tx })
        .await
        .expect("handle_sub_should_still_run");

    let mut next_check = tokio::time::Instant::now() + CHECK_INTERVAL;
    let mut last_seen = LastSeen::default();
    loop {
        match timeout_at(next_check, rx.recv()).await {
            Ok(None) => unreachable!("subscribers should never be dropped"),
            Ok(Some(SubMessage::Reading(r))) => last_seen.update(r),
            Ok(Some(_)) => (),
            Err(_timeout) => {
                last_seen.check_and_bite(&registar);
                next_check = Instant::now() + CHECK_INTERVAL;
            }
        }
    }
}
