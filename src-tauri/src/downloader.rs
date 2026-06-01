use std::path::Path;
use std::fs::{self, File};
use std::io::{self, Write, Read};
use tauri::{AppHandle, Emitter};
use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct ProgressPayload {
    pub step: String,
    pub progress: f64, // 0.0 to 100.0
    pub status: String,
}

pub fn download_file(
    url: &str, 
    dest_path: &Path, 
    app: &AppHandle, 
    step_name: &str
) -> Result<(), String> {
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    
    let mut response = reqwest::blocking::Client::new()
        .get(url)
        .header("User-Agent", "AndroFlit-App")
        .send()
        .map_err(|e| format!("Failed to send download request: {}", e))?;
        
    let total_size = response
        .content_length()
        .unwrap_or(0);
        
    let mut file = File::create(dest_path)
        .map_err(|e| format!("Failed to create local download file: {}", e))?;
        
    let mut downloaded: u64 = 0;
    let mut buffer = [0; 8192];
    let mut last_emit = std::time::Instant::now();
    
    let mut last_speed_time = std::time::Instant::now();
    let mut last_downloaded: u64 = 0;
    let mut current_speed_mbps = 0.0;
    
    loop {
        if crate::CANCEL_FIX.load(std::sync::atomic::Ordering::Relaxed) {
            return Err("Download cancelled by user".to_string());
        }

        let bytes_read = response
            .read(&mut buffer)
            .map_err(|e| format!("Failed reading download stream: {}", e))?;
            
        if bytes_read == 0 {
            break;
        }
        
        file.write_all(&buffer[..bytes_read])
            .map_err(|e| format!("Failed writing chunk to disk: {}", e))?;
            
        downloaded += bytes_read as u64;
        
        if total_size > 0 {
            let progress = (downloaded as f64 / total_size as f64) * 100.0;
            
            let time_since_last_speed = last_speed_time.elapsed().as_millis();
            if time_since_last_speed > 500 { // Update speed every 500ms
                let bytes_diff = downloaded - last_downloaded;
                current_speed_mbps = (bytes_diff as f64 / 1_048_576.0) / (time_since_last_speed as f64 / 1000.0);
                last_downloaded = downloaded;
                last_speed_time = std::time::Instant::now();
            }

            // Emit progress updates capped at every 100ms to avoid overwhelming the IPC channel
            if last_emit.elapsed().as_millis() > 100 || downloaded == total_size {
                let speed_str = if current_speed_mbps > 0.0 {
                    format!(" @ {:.1} MB/s", current_speed_mbps)
                } else {
                    String::new()
                };

                let _ = app.emit("download-progress", ProgressPayload {
                    step: step_name.to_string(),
                    progress,
                    status: format!("Downloading: {:.1}% ({:.1} MB / {:.1} MB){}", 
                        progress, 
                        downloaded as f64 / 1_048_576.0, 
                        total_size as f64 / 1_048_576.0,
                        speed_str
                    ),
                });
                last_emit = std::time::Instant::now();
            }
        }
    }
    
    Ok(())
}

pub fn unzip_file(
    zip_path: &Path, 
    extract_dir: &Path, 
    app: &AppHandle, 
    step_name: &str
) -> Result<(), String> {
    fs::create_dir_all(extract_dir).map_err(|e| e.to_string())?;
    
    let file = File::open(zip_path)
        .map_err(|e| format!("Failed to open downloaded zip: {}", e))?;
        
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Failed to parse zip archive: {}", e))?;
        
    let total_files = archive.len();
    let mut last_emit = std::time::Instant::now();
    
    for i in 0..total_files {
        if crate::CANCEL_FIX.load(std::sync::atomic::Ordering::Relaxed) {
            return Err("Extraction cancelled by user".to_string());
        }

        let mut file = archive.by_index(i)
            .map_err(|e| format!("Failed to read file from archive index: {}", e))?;
            
        let outpath = match file.enclosed_name() {
            Some(path) => extract_dir.join(path),
            None => continue,
        };
        
        if file.name().ends_with('/') {
            fs::create_dir_all(&outpath).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
            }
            let mut outfile = File::create(&outpath)
                .map_err(|e| format!("Failed to create destination file: {}", e))?;
            io::copy(&mut file, &mut outfile)
                .map_err(|e| format!("Failed to write decompressed contents: {}", e))?;
        }
        
        // Dynamic progress update for decompression
        let progress = (i as f64 / total_files as f64) * 100.0;
        if last_emit.elapsed().as_millis() > 200 || i == total_files - 1 {
            let file_name = file.name().split('/').last().unwrap_or("...");
            let short_name = if file_name.len() > 30 {
                format!("{}...", &file_name[..27])
            } else {
                file_name.to_string()
            };

            let _ = app.emit("download-progress", ProgressPayload {
                step: step_name.to_string(),
                progress,
                status: format!("Extracting [{}] ({:.0}%): {}/{}", short_name, progress, i + 1, total_files),
            });
            last_emit = std::time::Instant::now();
        }
    }
    
    Ok(())
}
