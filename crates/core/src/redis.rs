use fred::prelude::*;

#[derive(Clone)]
pub struct RedisClient {
    pub client: Client,
}

impl RedisClient {
    pub async fn new(url: &str) -> Result<Self, Error> {
        let config = Config::from_url(url)?;
        let client = Client::new(config, None, None, None);
        client.connect();
        client.wait_for_connect().await?;
        Ok(Self { client })
    }

    pub async fn publish_job(&self, stream: &str, payload: &str) -> Result<String, Error> {
        let id: String = self
            .client
            .xadd(stream, false, None, "*", ("payload", payload))
            .await?;
        Ok(id)
    }

    pub async fn ack(&self, stream: &str, group: &str, id: &str) -> Result<(), Error> {
        let _: i64 = self.client.xack(stream, group, id).await?;
        Ok(())
    }

    pub async fn ensure_group(&self, stream: &str, group: &str) -> Result<(), Error> {
        let result: Result<(), Error> = self.client.xgroup_create(stream, group, "$", true).await;

        match result {
            Ok(_) => Ok(()),
            Err(e) if e.details().contains("BUSYGROUP") => Ok(()),
            Err(e) => Err(e),
        }
    }
}
