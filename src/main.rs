use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use log::{error, info, warn};
use notify::{recommended_watcher, RecursiveMode, Result as NotifyResult, Watcher};
use warp::Filter;

const ARTICLE_DIR: &str = "articles";
const PROCESSED_DIR: &str = "processed";
const CSS_URL: &str = "https://cdn.jsdelivr.net/npm/sakura.css/css/sakura.css";

fn get_all_article_paths() -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    info!("Reading articles from directory: {}", ARTICLE_DIR);

    match std::fs::read_dir(ARTICLE_DIR) {
        Ok(entries) => {
            let paths: Vec<PathBuf> = entries
                .filter_map(|entry| match entry {
                    Ok(e) => {
                        let path = e.path();
                        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md")
                        {
                            info!("Found article: {:?}", path);
                            Some(path)
                        } else {
                            None
                        }
                    }
                    Err(e) => {
                        warn!("Error reading directory entry: {}", e);
                        None
                    }
                })
                .collect();
            info!("Found {} articles", paths.len());
            Ok(paths)
        }
        Err(e) => {
            error!("Failed to read directory {}: {}", ARTICLE_DIR, e);
            Err(Box::new(e))
        }
    }
}

fn process_article(path: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    info!("Processing article: {:?}", path);

    let filename = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Failed to extract filename")?;

    let processed_path = Path::new(PROCESSED_DIR).join(format!("{}.html", filename));

    // Remove if exists
    if processed_path.exists() {
        match std::fs::remove_file(&processed_path) {
            Ok(_) => info!("Removed existing file: {:?}", processed_path),
            Err(e) => warn!("Failed to remove existing file: {}", e),
        }
    }

    // Read and process markdown
    let content = std::fs::read_to_string(path)?;
    let body = markdown::to_html(&content);
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title><link rel=\"stylesheet\" href=\"{}\"></head><body><p><a href=\"/\">Home</a></p>{}</body></html>",
        filename, CSS_URL, body
    );

    // Write to file
    std::fs::write(&processed_path, html)?;
    info!("Article processed and saved to: {:?}", processed_path);

    Ok(processed_path)
}

fn generate_homepage(paths: &[PathBuf]) -> Result<String, Box<dyn std::error::Error>> {
    let mut homepage_content = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Articles</title><link rel=\"stylesheet\" href=\"{}\"></head><body><h1>Articles</h1><ul>",
        CSS_URL
    );

    for path in paths {
        let filename = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("Failed to extract filename")?;

        homepage_content.push_str(&format!(
            "<li><a href=\"{}.html\">{}</a></li>",
            filename, filename
        ));
    }

    homepage_content.push_str("</ul></body></html>");
    Ok(homepage_content)
}

fn setup_watcher(processed_paths: Arc<Mutex<Vec<PathBuf>>>) -> NotifyResult<Box<dyn Watcher>> {
    let (tx, rx) = std::sync::mpsc::channel();

    let mut watcher = recommended_watcher(tx)?;
    watcher.watch(Path::new(ARTICLE_DIR), RecursiveMode::NonRecursive)?;

    let processed_paths_clone = Arc::clone(&processed_paths);
    std::thread::spawn(move || {
        for res in rx {
            match res {
                Ok(event) => {
                    info!("File change detected: {:?}", event);

                    if let Ok(paths) = get_all_article_paths() {
                        let new_processed: Vec<PathBuf> = paths
                            .iter()
                            .filter_map(|path| match process_article(path) {
                                Ok(processed) => Some(processed),
                                Err(e) => {
                                    error!("Failed to process article {:?}: {}", path, e);
                                    None
                                }
                            })
                            .collect();

                        if let Ok(mut processed) = processed_paths_clone.lock() {
                            *processed = new_processed;
                            info!("Articles refreshed on file change");
                        }
                    }
                }
                Err(e) => error!("Watch error: {}", e),
            }
        }
    });

    Ok(Box::new(watcher))
}

#[tokio::main]
async fn main() {
    env_logger::init();

    info!("Starting Smdrs server...");

    let article_paths = match get_all_article_paths() {
        Ok(paths) => paths,
        Err(e) => {
            error!("Failed to read articles: {}", e);
            Vec::new()
        }
    };

    let initial_processed: Vec<PathBuf> = article_paths
        .iter()
        .filter_map(|path| match process_article(path) {
            Ok(processed) => Some(processed),
            Err(e) => {
                error!("Failed to process article {:?}: {}", path, e);
                None
            }
        })
        .collect();

    info!(
        "Successfully processed {} articles.",
        initial_processed.len()
    );

    // Wrap processed paths in Arc<Mutex<>> for shared mutable state
    let processed_paths = Arc::new(Mutex::new(initial_processed));

    // Set up file watcher
    let _watcher = match setup_watcher(Arc::clone(&processed_paths)) {
        Ok(w) => {
            info!("File watcher initialized for {}", ARTICLE_DIR);
            Some(w)
        }
        Err(e) => {
            error!("Failed to set up file watcher: {}", e);
            None
        }
    };

    let processed_paths_clone = Arc::clone(&processed_paths);
    let routes = warp::path::end().map(move || {
        let paths = processed_paths_clone
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match generate_homepage(&paths) {
            Ok(html) => warp::reply::with_header(html, "content-type", "text/html; charset=utf-8"),
            Err(e) => {
                error!("Failed to generate homepage: {}", e);
                warp::reply::with_header(
                    "<html><body><h1>Error</h1><p>Failed to generate homepage</p></body></html>"
                        .to_string(),
                    "content-type",
                    "text/html; charset=utf-8",
                )
            }
        }
    });

    let static_files = warp::fs::dir(PROCESSED_DIR);
    let routes = routes.or(static_files);

    let addr = ([127, 0, 0, 1], 3030);
    info!(
        "Server starting on http://{}:{}",
        addr.0
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join("."),
        addr.1
    );

    warp::serve(routes).run(addr).await;
}
