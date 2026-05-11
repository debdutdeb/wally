use anyhow::{Result, anyhow};
use home;
use std::path::PathBuf;
use std::process::Command;
use ureq;

pub async fn download(url: &str, writer: &mut impl std::io::Write) -> Result<()> {
    let resp = ureq::get(url).call()?;
    std::io::copy(&mut resp.into_body().into_reader(), writer)?;
    Ok(())
}

pub fn get_home_dir() -> Option<PathBuf> {
    home::home_dir()
}

// TODO: add one for linux, https://gitlab.com/debdutdeb/calgur/-/blob/master/wallpaper.c?ref_type=heads#L17
#[cfg(target_os = "macos")]
pub fn set_wallpaper(absolute_path: &str) -> Result<()> {
    let script = format!(
        "tell application \"Finder\" to set desktop picture to POSIX file \"{}\"",
        absolute_path
    );

    let output = Command::new("osascript").arg("-e").arg(&script).output()?;

    if !output.status.success() {
        return Err(anyhow!("Failed to set wallpaper via osascript"));
    }

    Ok(())
}

#[cfg(target_os = "linux")]
pub fn set_wallpaper(absolute_path: &str) -> Result<()> {
    Ok(wallpaper::set_from_path(&absolute_path).unwrap())
    // let output = Command::new("feh")
    //     .arg("--bg-fill")
    //     .arg(absolute_path)
    //     .output()?;
    // if !output.status.success() {
    //     return Err(anyhow!("Failed to set wallpaper via feh"));
    // }
    // Ok(())
}
