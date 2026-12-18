//! Loads the separately distributed browser UI from an explicit local directory.
use super::Response;
use std::{collections::HashMap, fs, io, path::Path};

pub(crate) struct WebAssets {
    files: HashMap<String, Response>,
}

impl WebAssets {
    pub(crate) fn load(directory: &Path) -> io::Result<Self> {
        let mut files = HashMap::new();
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.ends_with(".test.mjs") || name.ends_with("-test-fixture.mjs") {
                continue;
            }
            let content_type = match name.rsplit_once('.').map(|(_, extension)| extension) {
                Some("html") => "text/html; charset=utf-8",
                Some("js" | "mjs") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                _ => continue,
            };
            files.insert(
                name.to_owned(),
                Response {
                    status: 200,
                    content_type,
                    body: fs::read(entry.path())?,
                },
            );
        }
        for entry in ["index.html", "sketch-studio.html"] {
            if !files.contains_key(entry) {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("missing web asset {}", directory.join(entry).display()),
                ));
            }
        }
        Ok(Self { files })
    }

    pub(crate) fn response(&self, method: &str, target: &str) -> Option<Response> {
        if method != "GET" {
            return None;
        }
        let (path, _) = target.split_once('?').unwrap_or((target, ""));
        let name = match path {
            "/" => "index.html",
            "/studio" | "/studio/" => "sketch-studio.html",
            path => path.strip_prefix('/')?,
        };
        let asset = self.files.get(name)?;
        Some(Response {
            status: asset.status,
            content_type: asset.content_type,
            body: asset.body.clone(),
        })
    }
}
