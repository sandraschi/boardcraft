//! Search and download ready-made board designs from several public sources.

use crate::import_kicad;
use crate::store::BoardStore;
use crate::{BoardError, Result};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const USER_AGENT: &str = "BoardCraft/0.5.1 (https://github.com/sandraschi/boardcraft)";
const MAX_DOWNLOAD_BYTES: u64 = 80 * 1024 * 1024;
const MAX_PAGE_SIZE: u32 = 50;

pub const SOURCES: &[&str] = &[
    "kicad_demos",
    "github",
    "kitspace",
    "oshwhub",
    "openhardware",
    "gitlab",
];

pub fn catalog_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("boardcraft").join("catalog")
}

pub fn search(query: &str, sources: &[String], page: u32, page_size: u32) -> Result<Value> {
    let query = query.trim();
    if query.is_empty() {
        return Err(BoardError::InvalidInput(
            "catalog search needs a query, for example esp32 or coldfire".into(),
        ));
    }
    let page = page.max(1);
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let wanted = normalize_sources(sources)?;
    let mut hits = Vec::new();
    let mut source_notes = Vec::new();
    for source in &wanted {
        match search_one(source, query, page, page_size) {
            Ok(mut found) => hits.append(&mut found),
            Err(e) => source_notes.push(json!({
                "source": source,
                "error": e.to_string(),
            })),
        }
    }
    Ok(json!({
        "query": query,
        "page": page,
        "page_size": page_size,
        "sources": wanted,
        "count": hits.len(),
        "hits": hits,
        "source_errors": source_notes,
    }))
}

pub fn download(
    store: &BoardStore,
    source: &str,
    id: &str,
    import: bool,
    project_id: Option<&str>,
    replace: bool,
) -> Result<Value> {
    let source = source.trim();
    let id = id.trim();
    if source.is_empty() || id.is_empty() {
        return Err(BoardError::InvalidInput(
            "download needs a source and an id from a catalog search hit".into(),
        ));
    }
    if !SOURCES.contains(&source) {
        return Err(BoardError::InvalidInput(format!(
            "unknown catalog source {source}"
        )));
    }
    let dest = catalog_root().join(source).join(safe_id(id));
    fs::create_dir_all(&dest)?;
    let fetched = fetch_one(source, id, &dest)?;
    let kicad_pro = find_kicad_pro(&dest);
    let meta = json!({
        "source": source,
        "id": id,
        "title": fetched.title,
        "page_url": fetched.page_url,
        "download_url": fetched.download_url,
        "local_dir": dest.display().to_string(),
        "kicad_pro": kicad_pro.as_ref().map(|p| p.display().to_string()),
        "kicad_ready": kicad_pro.is_some(),
        "note": fetched.note,
    });
    fs::write(
        dest.join("catalog-item.json"),
        serde_json::to_vec_pretty(&meta)?,
    )?;
    let mut imported = Value::Null;
    if import {
        let Some(pro) = kicad_pro.as_ref() else {
            return Err(BoardError::InvalidInput(format!(
                "downloaded {source}:{id} has no KiCad project file to open; saved at {}",
                dest.display()
            )));
        };
        let pid = match project_id {
            Some(p) if !p.trim().is_empty() => p.trim().to_string(),
            _ => slug_project_id(source, id),
        };
        imported = import_downloaded(store, &pid, pro, &fetched.title, replace)?;
    }
    Ok(json!({
        "ok": true,
        "item": meta,
        "imported": imported,
    }))
}

pub fn list_downloads() -> Result<Value> {
    let root = catalog_root();
    let mut items = Vec::new();
    if root.is_dir() {
        collect_items(&root, &mut items)?;
    }
    Ok(json!({
        "root": root.display().to_string(),
        "count": items.len(),
        "items": items,
    }))
}

struct Fetched {
    title: String,
    page_url: String,
    download_url: String,
    note: String,
}

fn normalize_sources(sources: &[String]) -> Result<Vec<String>> {
    if sources.is_empty() {
        return Ok(SOURCES.iter().map(|s| (*s).to_string()).collect());
    }
    let mut out = Vec::new();
    for raw in sources {
        let name = raw.trim().to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        if !SOURCES.contains(&name.as_str()) {
            return Err(BoardError::InvalidInput(format!(
                "unknown catalog source {name}"
            )));
        }
        if !out.iter().any(|s| s == &name) {
            out.push(name);
        }
    }
    if out.is_empty() {
        return Err(BoardError::InvalidInput(
            "no catalog source selected".into(),
        ));
    }
    Ok(out)
}

fn search_one(source: &str, query: &str, page: u32, page_size: u32) -> Result<Vec<Value>> {
    match source {
        "kicad_demos" => search_kicad_demos(query),
        "github" => search_github(query, page, page_size),
        "kitspace" => search_kitspace(query, page, page_size),
        "oshwhub" => search_oshwhub(query, page, page_size),
        "openhardware" => search_openhardware(query, page, page_size),
        "gitlab" => search_gitlab(query, page, page_size),
        other => Err(BoardError::InvalidInput(format!(
            "unknown catalog source {other}"
        ))),
    }
}

fn search_kicad_demos(query: &str) -> Result<Vec<Value>> {
    let Some(dir) = kicad_demos_dir() else {
        return Err(BoardError::Toolchain(
            "KiCad 10 demos folder was not found on this machine".into(),
        ));
    };
    let needle = query.to_ascii_lowercase();
    let mut hits = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|e| {
        BoardError::Toolchain(format!("cannot read KiCad demos {}: {e}", dir.display()))
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.to_ascii_lowercase().contains(&needle) {
            continue;
        }
        let kicad = find_kicad_pro(&path).is_some();
        hits.push(hit(
            "kicad_demos",
            &name,
            &name,
            "KiCad 10 stock demo on this machine",
            &path.display().to_string(),
            true,
            kicad,
        ));
    }
    hits.sort_by(|a, b| {
        a.get("id")
            .and_then(Value::as_str)
            .cmp(&b.get("id").and_then(Value::as_str))
    });
    Ok(hits)
}

fn search_github(query: &str, page: u32, page_size: u32) -> Result<Vec<Value>> {
    let q = github_query(query);
    let url = format!(
        "https://api.github.com/search/repositories?q={}&per_page={page_size}&page={page}",
        urlencoding_lite(&q)
    );
    let body = http_get_json(&url)?;
    let items = body
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(items
        .iter()
        .filter_map(|item| {
            let id = item.get("full_name")?.as_str()?;
            let title = item.get("name").and_then(Value::as_str).unwrap_or(id);
            let desc = item
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            let page_url = item.get("html_url").and_then(Value::as_str).unwrap_or("");
            Some(hit("github", id, title, desc, page_url, true, true))
        })
        .collect())
}

fn search_kitspace(query: &str, page: u32, page_size: u32) -> Result<Vec<Value>> {
    let text =
        http_get_text("https://raw.githubusercontent.com/kitspace/kitspace-v2/master/boards.txt")?;
    let needle = query.to_ascii_lowercase();
    let matched: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && line.to_ascii_lowercase().contains(&needle))
        .collect();
    Ok(page_slice(&matched, page, page_size)
        .into_iter()
        .map(|url| {
            let title = url.trim_end_matches('/').rsplit('/').next().unwrap_or(url);
            hit(
                "kitspace",
                url,
                title,
                "Listed in Kitspace boards.txt",
                url,
                true,
                true,
            )
        })
        .collect())
}

fn search_oshwhub(query: &str, page: u32, page_size: u32) -> Result<Vec<Value>> {
    let body = json!({
        "type": "project",
        "keywords": query,
        "category": "",
        "sort": "synthesize",
        "page": page,
        "pageSize": page_size,
    });
    let resp = http_post_json("https://oshwhub.com/api/search/data", &body)?;
    let lists = resp
        .pointer("/result/lists")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(lists
        .iter()
        .filter_map(|item| {
            let id = item.get("path")?.as_str()?;
            let title = item.get("name").and_then(Value::as_str).unwrap_or(id);
            let desc = item
                .get("introduction")
                .and_then(Value::as_str)
                .unwrap_or("");
            let page_url = format!("https://oshwhub.com/{id}");
            Some(hit("oshwhub", id, title, desc, &page_url, true, false))
        })
        .collect())
}

fn search_openhardware(query: &str, page: u32, page_size: u32) -> Result<Vec<Value>> {
    let url = format!(
        "https://openhardware.directory/projects/search/{}/export.json",
        urlencoding_lite(query)
    );
    let body = http_get_json(&url)?;
    let items = body
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let start = ((page - 1) * page_size) as usize;
    Ok(items
        .into_iter()
        .skip(start)
        .take(page_size as usize)
        .filter_map(|item| {
            let id = item.get("slug")?.as_str()?.to_string();
            let title = item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or(&id)
                .to_string();
            let desc = item
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let page_url = item
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let github = item
                .pointer("/links/githubUrl")
                .and_then(Value::as_str)
                .unwrap_or("");
            Some(hit(
                "openhardware",
                &id,
                &title,
                &desc,
                &page_url,
                !github.is_empty(),
                !github.is_empty(),
            ))
        })
        .collect())
}

fn search_gitlab(query: &str, page: u32, page_size: u32) -> Result<Vec<Value>> {
    let q = github_query(query);
    let url = format!(
        "https://gitlab.com/api/v4/projects?search={}&simple=true&per_page={page_size}&page={page}",
        urlencoding_lite(&q)
    );
    let body = http_get_json(&url)?;
    let items = body.as_array().cloned().unwrap_or_default();
    Ok(items
        .iter()
        .filter_map(|item| {
            let id = item.get("path_with_namespace")?.as_str()?;
            let title = item.get("name").and_then(Value::as_str).unwrap_or(id);
            let desc = item
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            let page_url = item.get("web_url").and_then(Value::as_str).unwrap_or("");
            Some(hit("gitlab", id, title, desc, page_url, true, true))
        })
        .collect())
}

fn fetch_one(source: &str, id: &str, dest: &Path) -> Result<Fetched> {
    match source {
        "kicad_demos" => fetch_kicad_demo(id, dest),
        "github" => fetch_github(id, dest),
        "kitspace" => fetch_kitspace(id, dest),
        "oshwhub" => fetch_oshwhub(id, dest),
        "openhardware" => fetch_openhardware(id, dest),
        "gitlab" => fetch_gitlab(id, dest),
        other => Err(BoardError::InvalidInput(format!(
            "unknown catalog source {other}"
        ))),
    }
}

fn fetch_kicad_demo(id: &str, dest: &Path) -> Result<Fetched> {
    let Some(root) = kicad_demos_dir() else {
        return Err(BoardError::Toolchain(
            "KiCad 10 demos folder was not found on this machine".into(),
        ));
    };
    let src = root.join(id);
    if !src.is_dir() {
        return Err(BoardError::NotFound(format!(
            "KiCad demo {id} is not in {}",
            root.display()
        )));
    }
    copy_dir(&src, dest)?;
    Ok(Fetched {
        title: id.to_string(),
        page_url: src.display().to_string(),
        download_url: src.display().to_string(),
        note: "Copied from the local KiCad 10 demos folder.".into(),
    })
}

fn fetch_github(id: &str, dest: &Path) -> Result<Fetched> {
    let url = format!("https://api.github.com/repos/{id}/zipball");
    download_and_extract(&url, dest)?;
    Ok(Fetched {
        title: id.to_string(),
        page_url: format!("https://github.com/{id}"),
        download_url: url,
        note: "GitHub zipball extracted into the catalog folder.".into(),
    })
}

fn fetch_kitspace(id: &str, dest: &Path) -> Result<Fetched> {
    if let Some(repo) = github_full_name(id) {
        return fetch_github(&repo, dest).map(|mut f| {
            f.page_url = id.to_string();
            f.note = "Kitspace listing downloaded from the GitHub repository.".into();
            f
        });
    }
    fs::write(
        dest.join("source-url.txt"),
        format!("{id}\nKitspace listed this board. BoardCraft can download GitHub repositories directly.\n"),
    )?;
    Ok(Fetched {
        title: id.rsplit('/').next().unwrap_or(id).to_string(),
        page_url: id.to_string(),
        download_url: id.to_string(),
        note: "Saved the Kitspace URL. This listing is not a GitHub repository, so no KiCad zip was fetched.".into(),
    })
}

fn fetch_oshwhub(id: &str, dest: &Path) -> Result<Fetched> {
    let page_url = format!("https://oshwhub.com/{id}");
    let detail_url = format!("https://oshwhub.com/api/project/{id}");
    let detail = http_get_json(&detail_url).unwrap_or_else(|_| json!({ "path": id }));
    fs::write(
        dest.join("oshwhub.json"),
        serde_json::to_vec_pretty(&detail)?,
    )?;
    fs::write(
        dest.join("source-url.txt"),
        format!("{page_url}\nOSHWHub does not publish a public KiCad zip in the project detail payload. Open the page to download attachments.\n"),
    )?;
    if let Some(atts) = detail
        .pointer("/result/attachments")
        .and_then(Value::as_array)
    {
        for att in atts {
            let Some(url) = att.get("url").and_then(Value::as_str) else {
                continue;
            };
            let name = att
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("attachment.bin");
            let safe = safe_id(name);
            if let Ok(bytes) = http_get_bytes(url) {
                let _ = fs::write(dest.join(safe), bytes);
            }
        }
    }
    Ok(Fetched {
        title: detail
            .pointer("/result/name")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_string(),
        page_url,
        download_url: detail_url,
        note: "Saved OSHWHub metadata and any public attachments. A KiCad project file is often not in that payload.".into(),
    })
}

fn fetch_openhardware(id: &str, dest: &Path) -> Result<Fetched> {
    let url = format!(
        "https://openhardware.directory/projects/search/{}/export.json",
        urlencoding_lite(id)
    );
    let body = http_get_json(&url)
        .or_else(|_| http_get_json("https://openhardware.directory/projects/export.json"))?;
    let item = body
        .get("items")
        .and_then(Value::as_array)
        .and_then(|items| {
            items.iter().find(|it| {
                it.get("slug").and_then(Value::as_str) == Some(id)
                    || it.get("title").and_then(Value::as_str) == Some(id)
            })
        })
        .cloned()
        .unwrap_or_else(|| json!({ "slug": id }));
    fs::write(
        dest.join("openhardware.json"),
        serde_json::to_vec_pretty(&item)?,
    )?;
    let github = item
        .pointer("/links/githubUrl")
        .and_then(Value::as_str)
        .unwrap_or("");
    if let Some(repo) = github_full_name(github) {
        let mut fetched = fetch_github(&repo, dest)?;
        fetched.title = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_string();
        fetched.page_url = item
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or(github)
            .to_string();
        fetched.note =
            "Open Hardware Directory entry downloaded from its GitHub repository.".into();
        return Ok(fetched);
    }
    Ok(Fetched {
        title: item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_string(),
        page_url: item
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        download_url: github.to_string(),
        note: "Saved Open Hardware Directory metadata. No GitHub repository was listed.".into(),
    })
}

fn fetch_gitlab(id: &str, dest: &Path) -> Result<Fetched> {
    let encoded = urlencoding_lite(id);
    let url = format!("https://gitlab.com/api/v4/projects/{encoded}/repository/archive.zip");
    download_and_extract(&url, dest)?;
    Ok(Fetched {
        title: id.to_string(),
        page_url: format!("https://gitlab.com/{id}"),
        download_url: url,
        note: "GitLab archive extracted into the catalog folder.".into(),
    })
}

fn import_downloaded(
    store: &BoardStore,
    project_id: &str,
    kicad_pro: &Path,
    display_name: &str,
    replace: bool,
) -> Result<Value> {
    let root = catalog_root();
    fs::create_dir_all(&root)?;
    let project =
        import_kicad::build_project(&root, kicad_pro, project_id, Some(display_name.to_string()))?;
    let replaced = store.list_projects()?.iter().any(|p| p.id == project.id);
    if replaced && !replace {
        return Err(BoardError::InvalidInput(format!(
            "project id {} is already registered; choose another id, or pass replace",
            project.id
        )));
    }
    store.upsert_project(&project)?;
    Ok(json!({
        "project_id": project.id,
        "display_name": project.display_name,
        "root_path": project.root_path,
        "replaced": replaced,
    }))
}

fn hit(
    source: &str,
    id: &str,
    title: &str,
    description: &str,
    page_url: &str,
    downloadable: bool,
    kicad_likely: bool,
) -> Value {
    json!({
        "source": source,
        "id": id,
        "title": title,
        "description": description,
        "page_url": page_url,
        "downloadable": downloadable,
        "kicad_likely": kicad_likely,
    })
}

fn github_query(query: &str) -> String {
    if query.to_ascii_lowercase().contains("kicad") {
        query.to_string()
    } else {
        format!("{query} kicad")
    }
}

fn github_full_name(url: &str) -> Option<String> {
    let trimmed = url.trim().trim_end_matches('/').trim_end_matches(".git");
    let rest = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))?;
    let mut parts = rest.split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

fn kicad_demos_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\KiCad\10.0\share\kicad\demos"),
        PathBuf::from(r"C:\Program Files\KiCad\9.0\share\kicad\demos"),
    ];
    candidates.into_iter().find(|p| p.is_dir())
}

fn find_kicad_pro(root: &Path) -> Option<PathBuf> {
    let mut found = Vec::new();
    walk_kicad_pro(root, 0, &mut found);
    found.sort_by_key(|p| p.components().count());
    found.into_iter().next()
}

fn walk_kicad_pro(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_kicad_pro(&path, depth + 1, out);
        } else if path.extension().is_some_and(|e| e == "kicad_pro") {
            out.push(path);
        }
    }
}

fn copy_dir(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dest.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn download_and_extract(url: &str, dest: &Path) -> Result<()> {
    let bytes = http_get_bytes(url)?;
    let zip_path = dest.join("download.zip");
    fs::write(&zip_path, &bytes)?;
    extract_zip(&zip_path, dest)?;
    Ok(())
}

fn extract_zip(zip_path: &Path, dest: &Path) -> Result<()> {
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| BoardError::InvalidInput(format!("zip open failed: {e}")))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| BoardError::InvalidInput(format!("zip entry {i}: {e}")))?;
        let Some(rel) = entry.enclosed_name() else {
            return Err(BoardError::InvalidInput(
                "zip entry tried to leave the download folder".into(),
            ));
        };
        let out = dest.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut outfile = File::create(&out)?;
        std::io::copy(&mut entry, &mut outfile)?;
    }
    Ok(())
}

fn collect_items(dir: &Path, out: &mut Vec<Value>) -> Result<()> {
    let meta = dir.join("catalog-item.json");
    if meta.is_file() {
        let text = fs::read_to_string(&meta)?;
        out.push(serde_json::from_str(&text)?);
        return Ok(());
    }
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_items(&path, out)?;
        }
    }
    Ok(())
}

fn page_slice<'a>(items: &'a [&'a str], page: u32, page_size: u32) -> Vec<&'a str> {
    let start = ((page - 1) * page_size) as usize;
    items
        .iter()
        .skip(start)
        .take(page_size as usize)
        .copied()
        .collect()
}

fn safe_id(id: &str) -> String {
    let mut out = String::new();
    for c in id.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "item".into()
    } else {
        out
    }
}

fn slug_project_id(source: &str, id: &str) -> String {
    let raw = format!("{source}-{id}").to_ascii_lowercase();
    let mut out = String::new();
    for c in raw.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    let mut slug = if trimmed.is_empty() {
        "catalog-item".to_string()
    } else {
        trimmed.to_string()
    };
    if slug.len() > 64 {
        slug.truncate(64);
        slug = slug.trim_end_matches('-').to_string();
    }
    if !slug
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    {
        slug = format!("c{slug}");
    }
    slug
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(25))
        .user_agent(USER_AGENT)
        .build()
}

fn http_get_text(url: &str) -> Result<String> {
    agent()
        .get(url)
        .set("Accept", "application/json, text/plain, */*")
        .call()
        .map_err(|e| BoardError::Toolchain(format!("GET {url}: {e}")))?
        .into_string()
        .map_err(|e| BoardError::Toolchain(format!("GET {url} body: {e}")))
}

fn http_get_json(url: &str) -> Result<Value> {
    let text = http_get_text(url)?;
    serde_json::from_str(&text)
        .map_err(|e| BoardError::Toolchain(format!("GET {url} was not JSON: {e}")))
}

fn http_post_json(url: &str, body: &Value) -> Result<Value> {
    agent()
        .post(url)
        .set("Accept", "application/json")
        .send_json(body.clone())
        .map_err(|e| BoardError::Toolchain(format!("POST {url}: {e}")))?
        .into_json()
        .map_err(|e| BoardError::Toolchain(format!("POST {url} JSON: {e}")))
}

fn http_get_bytes(url: &str) -> Result<Vec<u8>> {
    let resp = agent()
        .get(url)
        .set("Accept", "application/octet-stream, application/zip, */*")
        .call()
        .map_err(|e| BoardError::Toolchain(format!("GET {url}: {e}")))?;
    let mut reader = resp.into_reader().take(MAX_DOWNLOAD_BYTES + 1);
    let mut buf = Vec::new();
    reader
        .read_to_end(&mut buf)
        .map_err(|e| BoardError::Toolchain(format!("GET {url} download: {e}")))?;
    if buf.len() as u64 > MAX_DOWNLOAD_BYTES {
        return Err(BoardError::InvalidInput(format!(
            "download from {url} is larger than {MAX_DOWNLOAD_BYTES} bytes"
        )));
    }
    Ok(buf)
}

fn urlencoding_lite(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_name_from_url() {
        assert_eq!(
            github_full_name("https://github.com/kitspace-forks/arduino-uno"),
            Some("kitspace-forks/arduino-uno".into())
        );
        assert!(github_full_name("https://git.defproc.co.uk/DefProc/piezo-sensor").is_none());
    }

    #[test]
    fn slug_is_a_valid_project_id() {
        let id = slug_project_id("github", "mattvenn/esp8266-breakout");
        assert!(import_kicad::validate_project_id(&id).is_ok(), "{id}");
    }

    #[test]
    fn empty_query_is_refused() {
        assert!(search("  ", &[], 1, 20).is_err());
    }

    #[test]
    fn local_kicad_demo_search_finds_coldfire_when_kicad_is_installed() {
        if kicad_demos_dir().is_none() {
            return;
        }
        let hits = search_kicad_demos("coldfire").unwrap_or_default();
        assert!(
            hits.iter().any(|h| {
                h.get("id").and_then(Value::as_str) == Some("kit-dev-coldfire-xilinx_5213")
            }),
            "{hits:?}"
        );
    }
}
