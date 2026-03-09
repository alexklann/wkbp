use anyhow::Result;
use serde::{Deserialize, Serialize};

const WANIKANI_URL: &str =
    "https://api.wanikani.com/v2/assignments?immediately_available_for_review";

#[derive(Deserialize, Serialize, Debug)]
pub struct WaniKaniAPIData {
    pub total_count: u16,
}

impl Default for WaniKaniAPIData {
    fn default() -> Self {
        Self { total_count: 0 }
    }
}

pub async fn get_wanikani_reviews(wanikani_token: &String) -> Result<WaniKaniAPIData> {
    let client = reqwest::Client::new();
    let response = client
        .get(WANIKANI_URL)
        .bearer_auth(wanikani_token)
        .send()
        .await?
        .json::<WaniKaniAPIData>()
        .await?;
    Ok(response)
}
