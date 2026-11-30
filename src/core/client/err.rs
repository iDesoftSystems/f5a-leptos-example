use leptos::logging;
use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum ApiError {
    #[error("something went wrong: {0}")]
    Displayable(String),

    #[error("something went wrong. please try again later")]
    Silent(String),
}

impl From<gloo_net::Error> for ApiError {
    fn from(value: gloo_net::Error) -> Self {
        logging::error!(
            "ClientError: a net error occurred with message: {}",
            value.to_string()
        );

        match value {
            gloo_net::Error::JsError(js_error) => ApiError::Displayable(js_error.to_string()),
            gloo_net::Error::SerdeError(_error) => {
                ApiError::Displayable("unexpected data format from server.".into())
            }
            gloo_net::Error::GlooError(msg) => ApiError::Displayable(msg),
        }
    }
}
