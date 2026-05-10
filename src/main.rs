mod helpers;
mod reddit;

use anyhow::{Result, anyhow};
use std::path::Path;
use std::fs::File;
use tokio;

#[tokio::main]
async fn main() -> Result<()> {
    let wallpaper = reddit::get_random_wallpaper().await?;

    println!("Found a wallpaper for you! -> {}", wallpaper.title);

    let extension = if let Some(ext) = Path::new(&wallpaper.url).extension() {
        ext.to_str().unwrap_or("jpeg")
    } else {
        "jpeg"
    };

    let home = helpers::get_home_dir().ok_or_else(|| anyhow!("failed to get homedir"))?;

    let filename = format!("{}.{}", wallpaper.title, extension);
    let wally_dir = home.join(".wally");

    if !wally_dir.exists() {
        std::fs::create_dir(&wally_dir)?;
    }

    let full_path = wally_dir.join(filename);

    let mut output_file = File::create(&full_path)?;

    println!("Downloading {} to {}", wallpaper.url, full_path.to_str().unwrap());

    helpers::download(&wallpaper.url, &mut output_file).await?;

    println!("Setting wallpaper {}!", full_path.to_str().unwrap());

    helpers::set_wallpaper(&full_path.to_str().unwrap())?;

    Ok(())
}
