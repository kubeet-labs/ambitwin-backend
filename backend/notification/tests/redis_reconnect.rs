//! Own binary on purpose: the kill drops every client on the server, and cargo runs one binary at a time.

use notification::adapters::driven::redis_bus::RedisBus;
use notification::service::ports::Cooldown;

#[tokio::test]
async fn the_bus_works_again_after_redis_drops_its_connection() {
    let url = std::env::var("REDIS_URL").expect("REDIS_URL is set by docker-compose.test.yml");
    let bus = RedisBus::connect(&url).await.unwrap();
    bus.take("cooldown:reconnect", 300).await.unwrap();

    let mut admin = redis::Client::open(url)
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    redis::cmd("CLIENT")
        .arg(&["KILL", "TYPE", "normal"])
        .exec_async(&mut admin)
        .await
        .unwrap();
    // the first call only finds out that the connection is gone
    assert!(bus.take("cooldown:reconnect", 300).await.is_err());

    assert!(!bus.take("cooldown:reconnect", 300).await.unwrap());
}
