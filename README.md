# Sora Downloader

A fast and easy-to-install CLI tool written in Rust for downloading watermarkless Sora videos from the CDN.

## Installation

### Option 1: Install via Cargo (Recommended)
```bash
cargo install --path .
```

### Option 2: Build and Run Locally
```bash
git clone <this-repo>
cd sora
cargo build --release
# The binary will be in ./target/release/sora
```

### Option 3: Add to PATH
After building with `cargo build --release`, you can copy the binary to your PATH:
```bash
sudo cp target/release/sora /usr/local/bin/
```

## Usage

### Basic Usage
```bash
# Download a public Sora video
sora https://sora.chatgpt.com/p/s_6937efe762488191aa5e56c0775d86fa

# Specify custom output filename/path
sora https://sora.chatgpt.com/p/s_6937efe762488191aa5e56c0775d86fa -o /tmp/myvideo.mp4
sora https://sora.chatgpt.com/p/s_6937efe762488191aa5e56c0775d86fa --output custom_name.mp4
```

### Help
```bash
sora --help
```

## Features

- ✅ **Fast downloads** with progress bar
- ✅ **Validates Sora URLs** - only accepts `sora.chatgpt.com` URLs
- ✅ **Detects draft vs public videos** - informs user if video needs to be published first
- ✅ **Custom output paths** - specify where to save the video with `-o` or `--output`
- ✅ **Automatic file naming** - uses video ID as filename by default
- ✅ **Error handling** - clear error messages for common issues

## URL Format Support

### Supported (Public Videos)
```
https://sora.chatgpt.com/p/{video_id}
```
Example: `https://sora.chatgpt.com/p/s_6937efe762488191aa5e56c0775d86fa`

### Not Supported (Draft Videos)
```
https://sora.chatgpt.com/d/{video_id}
```
Example: `https://sora.chatgpt.com/d/gen_01kc2dt7p1fxzrcsb04v0hfh9h`

For draft videos, the tool will instruct you to publish the video first.

## Requirements

- Rust (for building from source)
- Internet connection for downloading videos

## Notes

- This tool specifically downloads from Sora's CDN at `https://oscdn2.dyysy.com/MP4/{video_id}.mp4`
- Videos must be public (indicated by `/p/` in the URL path) to be available on the CDN
- The tool validates video ID format (must start with `s_` or `gen_` and contain only alphanumeric characters and underscores)
- Progress bar shows download speed, ETA, and completion status
