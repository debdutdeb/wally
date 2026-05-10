# Wally 🦀

A lightweight, asynchronous CLI tool written in Rust to fetch and set random high-resolution wallpapers from the `/r/WQHD_Wallpaper` subreddit.

## Features

- **Asynchronous I/O**: Built with `tokio` and `ureq` for non-blocking network requests.
- **Smart Randomization**: Randomly selects from the latest hot posts, skipping pinned threads or posts without direct image links.
- **Cross-Platform Support**: 
  - ✅ **macOS**: Native wallpaper control via AppleScript (`osascript`).
  - 🛠️ **Linux**: Support planned via `feh` or `swaybg`.
- **Automatic Setup**: Handles hidden storage directory creation (`~/.wally`) and dynamic file extension detection.

## Installation

Ensure you have the Rust toolchain installed. 

```bash
# Clone the repository
git clone https://github.com/debdutdeb/wally
cd wally

cargo run
cargo build --release
```

### How it Works

- Fetch: Connects to the Reddit JSON API.
- Filter: Parses the response and ignores "Stickied" moderator posts.
- Select: Picks a random image candidate from the top results.
- Download: Streams the binary data to ~/.wally/ using std::io::copy.
- Apply: Triggers a system-level command to update your desktop background.

### Directory Structure
Wallpapers are stored locally to avoid re-downloading during a single session and to keep a history of your favorites:
- macOS/Linux: `~/.wally/`

### License
MIT
