use rand;
use rand::RngExt;
use serde::Deserialize;
use ureq;
use anyhow::{Result, anyhow};

// https://gitlab.com/debdutdeb/calgur/-/blob/master/example.json?ref_type=heads
#[derive(Deserialize)]
struct RedditError {
    message: String,
    error: u16,
}

#[derive(Deserialize)]
struct RedditResponseChildrenDataPreview {
    images: std::vec::Vec<RedditResponseChildrenDataPreviewImage>,
}

#[derive(Deserialize)]
struct RedditResponseChildrenDataPreviewImageSource {
    url: String,
    width: u32,
    height: u32,
}

#[derive(Deserialize)]
struct RedditResponseChildrenDataPreviewImage {
    source: RedditResponseChildrenDataPreviewImageSource,
}

#[derive(Deserialize)]
struct RedditResponseChildrenData {
    title: String,
    #[serde(rename = "url_overridden_by_dest")]
    pub url: Option<String>,
}

#[derive(Deserialize)]
struct RedditResponseChildren {
    data: RedditResponseChildrenData,
}

#[derive(Deserialize)]
struct RedditResponseData {
    children: std::vec::Vec<RedditResponseChildren>,
}

// https://gitlab.com/debdutdeb/calgur/-/blob/master/example(.data).json?ref_type=heads
#[derive(Deserialize)]
struct RedditResponse {
    data: RedditResponseData,
}

pub struct Wallpaper {
    pub title: String,
    pub url: String,
}

const API_URL: &str = "https://www.reddit.com/r/WQHD_Wallpaper/.json";

pub async fn get_random_wallpaper() -> Result<Wallpaper> {
    let mut resp = ureq::get(API_URL).call()?;

    if !resp.status().is_success() {
        return Err(anyhow!("non 2xx response code"));
    }

    let resp_str = resp.body_mut().read_to_string()?;

    if let Ok(maybe_err) = serde_json::from_str::<RedditError>(&resp_str) {
        return Err(anyhow!(maybe_err.message));
    }

    let reddit_response: RedditResponse = serde_json::from_str(&resp_str)?;

    for _ in 0..5 {
        let rnd_idx = rand::rng().random_range(0..reddit_response.data.children.len());
        let data = &reddit_response.data.children[rnd_idx].data;

        if let Some(u) = &data.url {
            return Ok(Wallpaper {
                title: data.title.clone(),
                url: u.clone(),
            });
        }
    }

    Err(anyhow!("no wallpaper found"))
}
