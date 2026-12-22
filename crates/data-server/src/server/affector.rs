use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use color_eyre::Result;
use governor::Quota;
use protocol::affector::Action;
use serde::{Deserialize, Serialize};
use slotmap::{DefaultKey, SlotMap};
use tokio::io::AsyncWriteExt;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::mpsc::{Receiver, Sender};

use tracing::{instrument, warn};

pub(crate) struct Registration {
    tx: tokio::sync::mpsc::Sender<protocol::Action>,
    controls: Vec<protocol::Action>,
    rate_limiter: governor::DefaultDirectRateLimiter,
}

impl std::fmt::Debug for Registration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registration")
            .field("controls", &self.controls)
            .finish()
    }
}

impl Registration {
    fn update(&mut self, new: Action) {
        let curr = self
            .controls
            .iter_mut()
            .find(|a| a.id() == new.id())
            .unwrap();
        *curr = new;
    }
}

#[derive(Clone, Default)]
pub struct Registar(Arc<Mutex<SlotMap<DefaultKey, Registration>>>);

impl std::fmt::Debug for Registar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let this = self.0.lock().unwrap();
        let list: Vec<_> = this.values().map(|r| format!("{r:?}")).collect();
        f.debug_struct("Registar").field("0", &list).finish()
    }
}

impl Registar {
    pub(crate) fn register(
        &self,
        tx: Sender<Action>,
        actions: Vec<Action>,
    ) -> DefaultKey {
        let mut this = self.0.lock().expect("nothing should panic");

        let to_remove: Vec<_> = this
            .iter_mut()
            .filter(|(_, reg)| {
                reg.controls.iter().any(|control| {
                    actions
                        .iter()
                        .any(|action| action.id() == control.id())
                })
            })
            .map(|(key, _)| key)
            .collect();

        for key in to_remove {
            this.remove(key)
                .expect("held lock so can not have been removed");
        }

        this.insert(Registration {
            tx,
            controls: actions,
            rate_limiter: governor::DefaultDirectRateLimiter::direct(
                Quota::per_second(NonZeroU32::new(1).expect("not zero"))
                    .allow_burst(NonZeroU32::new(5).expect("not zero")),
            ),
        })
    }

    pub(crate) fn remove(&self, key: DefaultKey) {
        let mut this = self.0.lock().expect("nothing should panic");
        let _ = this.remove(key); // Could have been removed by register
    }

    pub(crate) fn activate(&self, order: Action) -> Result<(), ActionError> {
        tracing::debug!("client is trying to activate: {order:?}");
        let mut this = self.0.lock().expect("nothing should panic");
        for possible_controller in
            this.iter_mut().map(|(_, reg)| reg).filter(|reg| {
                reg.controls
                    .iter()
                    .any(|control| control.id() == order.id())
            })
        {
            if possible_controller.rate_limiter.check().is_err() {
                return Err(ActionError::RateLimited);
            }
            if possible_controller.tx.try_send(order.clone()).is_ok() {
                possible_controller.update(order.clone());
                tracing::info!("client activated: {:?}", &order);
                return Ok(());
            };
        }

        Err(ActionError::Offline)
    }

    pub(crate) fn list(&self) -> Vec<Action> {
        let this = self.0.lock().expect("nothing should panic");
        this.iter()
            .flat_map(|(_, reg)| reg.controls.iter())
            .cloned()
            .collect()
    }
}

#[derive(Debug, thiserror::Error, Clone, Serialize, Deserialize)]
pub enum ActionError {
    #[error("Sensor node to which the affector belongs is offline")]
    Offline,
    #[error("Too many requests, ratelimited")]
    RateLimited,
}

#[instrument(skip_all)]
pub(super) async fn control_affectors(
    mut writer: OwnedWriteHalf,
    mut rx: Receiver<Action>,
) {
    while let Some(new_order) = rx.recv().await {
        let buf = new_order.encode();
        if let Err(e) = writer.write_all(&buf).await {
            warn!("Could not send action order: {e}");
            break;
        }
    }
}
