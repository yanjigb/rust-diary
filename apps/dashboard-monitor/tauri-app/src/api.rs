use gloo_net::http::{Request, Response};
use shared::{ApiError, Monitor};

const BASE_URL: &str = "http://localhost:3000";
const CLIENT: &str = "tauri";

fn to_text(error: gloo_net::Error) -> String {
    error.to_string()
}

async fn api_error(response: Response) -> String {
    match response.json::<ApiError>().await {
        Ok(body) => body.error,
        Err(_) => format!("The server answered {}", response.status()),
    }
}

pub async fn fetch_monitors() -> Result<Vec<Monitor>, String> {
    let response = Request::get(&format!("{}/monitors", BASE_URL))
        .header("x-client", CLIENT)
        .send()
        .await
        .map_err(to_text)?;

    if !response.ok() {
        return Err(api_error(response).await);
    }

    response.json::<Vec<Monitor>>().await.map_err(to_text)
}

pub async fn add_monitor(url: String) -> Result<Monitor, String> {
    let response = Request::post(&format!("{}/monitors", BASE_URL))
        .header("x-client", CLIENT)
        .json(&serde_json::json!({ "url": url }))
        .map_err(to_text)?
        .send()
        .await
        .map_err(to_text)?;

    if !response.ok() {
        return Err(api_error(response).await);
    }

    response.json::<Monitor>().await.map_err(to_text)
}

pub async fn remove_monitor(id: i64) -> Result<(), String> {
    let response = Request::delete(&format!("{}/monitors/{}", BASE_URL, id))
        .header("x-client", CLIENT)
        .send()
        .await
        .map_err(to_text)?;

    if !response.ok() {
        return Err(format!(
            "Delete failed: HTTP {} - {}",
            response.status(),
            api_error(response).await
        ));
    }

    Ok(())
}