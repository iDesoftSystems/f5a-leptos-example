use gloo_net::http::Request;
use serde::de::DeserializeOwned;

use crate::core::client::ApiError;

pub const API_URL: &str = "http://localhost:8080/api";

pub struct ApiClient;

impl ApiClient {
    pub async fn get<T>(url: &str) -> Result<T, ApiError>
    where
        T: DeserializeOwned,
    {
        let response = Request::get(url).send().await?;

        if !response.ok() {
            return Err(ApiError::Displayable("failed to fetch resource".into()));
        }

        let body = response.json::<T>().await?;

        Ok(body)
    }
}
