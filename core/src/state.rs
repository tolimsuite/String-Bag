use connectx::{Client, ClientConfig};

pub struct AppState {
    pub client: Client,
}

impl AppState {
    pub fn new() -> Self {
        Self::with_client(Client::with_config(ClientConfig::default()))
    }

    pub fn with_client(client: Client) -> Self {
        Self { client }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
