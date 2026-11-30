use crate::{
    core::client::{API_URL, ApiClient, ApiError},
    features::users::dto::UserPage,
};

pub async fn fetch_users(page: usize) -> Result<Vec<UserPage>, ApiError> {
    let response =
        ApiClient::get::<Vec<UserPage>>(&format!("{API_URL}/users?page={page}&page_size=10"))
            .await?;

    Ok(response)
}
