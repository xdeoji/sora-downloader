use anyhow::{anyhow, Result};
use clap::Parser;
use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use std::fs::File;
use std::io::Write;
use url::Url;

#[derive(Parser)]
#[command(name = "sora")]
#[command(about = "Download watermarkless Sora videos from CDN")]
#[command(version)]
struct Args {
    /// The Sora URL to download
    url: String,

    /// Output file name/path (optional)
    #[arg(short, long)]
    output: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Parse and validate the URL
    let url = Url::parse(&args.url)?;
    
    // Validate that it's a Sora URL
    if url.host_str() != Some("sora.chatgpt.com") {
        return Err(anyhow!("Invalid URL: Only Sora URLs from sora.chatgpt.com are supported"));
    }

    // Extract video ID and check if it's public or draft
    let path = url.path();
    let video_id = if path.starts_with("/p/") {
        // Public video
        path.strip_prefix("/p/").unwrap()
    } else if path.starts_with("/d/") {
        // Draft video
        return Err(anyhow!("This appears to be a draft video. Please publish the video to make it available for download."));
    } else {
        return Err(anyhow!("Invalid Sora URL format: Expected /p/ (public) or /d/ (draft) in path"));
    };

    // Validate video ID format (should start with 's_' or 'gen_' and be alphanumeric with underscores)
    if (!video_id.starts_with("s_") && !video_id.starts_with("gen_")) || 
       !video_id.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(anyhow!("Invalid video ID format: {}", video_id));
    }

    // Construct CDN URL
    let cdn_url = format!("https://oscdn2.dyysy.com/MP4/{}.mp4", video_id);
    
    // Determine output filename
    let output_path = match args.output {
        Some(path) => path,
        None => format!("{}.mp4", video_id),
    };

    println!("Downloading video from: {}", cdn_url);
    println!("Output file: {}", output_path);

    // Download the video
    download_video(&cdn_url, &output_path).await?;

    println!("\n✅ Download completed successfully!");
    
    Ok(())
}

async fn download_video(url: &str, output_path: &str) -> Result<()> {
    let client = reqwest::Client::new();
    
    // Make the request
    let response = client.get(url).send().await?;
    
    // Check if the request was successful
    if !response.status().is_success() {
        return Err(anyhow!("Failed to download video: HTTP {}", response.status()));
    }
    
    // Get the total file size for progress bar
    let total_size = response.content_length().unwrap_or(0);
    
    // Set up progress bar
    let pb = ProgressBar::new(total_size);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")?
        .progress_chars("#>-"));
    
    // Create output file
    let mut file = File::create(output_path)?;
    let mut stream = response.bytes_stream();
    
    // Download and write the file
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
        pb.inc(chunk.len() as u64);
    }
    
    pb.finish_with_message("Download completed");
    
    Ok(())
}
