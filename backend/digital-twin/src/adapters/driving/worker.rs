use std::sync::Arc;
use std::time::Duration;

use crate::service::provisioning::Provisioning;

const LEASE: Duration = Duration::from_secs(30);

// An upload whose lease ran out wakes nobody.
const RECOVERY_POLL: Duration = Duration::from_secs(5);

pub fn spawn(provisioning: Arc<Provisioning>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            match provisioning.provision_next(LEASE).await {
                Ok(true) => continue,
                Ok(false) => {}
                Err(e) => log::error!("provisioning loop stalled: {e:?}"),
            }
            provisioning.wait_for_upload(RECOVERY_POLL).await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::fakes::{FakeEvents, FakeQueue, FakeStore, FakeSync, building, eng_editor};
    use twin_schema::StartingThresholds;

    #[tokio::test]
    async fn an_accepted_upload_wakes_an_idle_worker() {
        let store = Arc::new(FakeStore::default());
        let provisioning = Arc::new(Provisioning::new(
            store.clone(),
            Arc::new(FakeQueue::default()),
            Arc::new(FakeSync::default()),
            Arc::new(FakeEvents::default()),
        ));
        spawn(provisioning.clone());
        tokio::time::sleep(Duration::from_millis(20)).await;

        provisioning
            .accept(building("b1"), StartingThresholds::default(), &eng_editor())
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;

        assert!(store.get("b1").is_some(), "still waiting for the slow poll");
    }
}
