use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub client: String,
    pub email: String,
    pub tagline: String,
    pub about: String,
    pub phone: String,
    pub location: String,
    pub home: String,
    pub services: String,
    pub contact: String,
    pub updated_at: u64,
    #[serde(default)]
    pub theme_mode: String,
    #[serde(default)]
    pub primary: String,
    #[serde(default)]
    pub font: String,
    #[serde(default)]
    pub spacing: String,
    #[serde(default)]
    pub align: String,
    #[serde(default)]
    pub built: bool,
}

#[derive(Debug, Deserialize)]
pub struct Draft {
    pub name: String,
    #[serde(default)]
    pub client: String,
    #[serde(default)]
    pub email: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Field {
    pub name: String,
    pub desc: String,
    pub value: String,
}

#[derive(Debug)]
pub struct PreviewFile {
    pub content_type: String,
    pub body: Vec<u8>,
}

pub struct Store {
    dir: PathBuf,
    templates: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    pub fn open(dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            templates: template_root(),
            lock: Mutex::new(()),
        })
    }

    pub fn list(&self) -> std::io::Result<Vec<Site>> {
        let _guard = self.lock.lock().expect("site lock");
        let mut sites = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path().join("site.json");
            if let Ok(raw) = fs::read_to_string(path) {
                if let Ok(mut site) = serde_json::from_str::<Site>(&raw) {
                    site.built = self.dir.join(&site.id).join("dist/index.html").is_file();
                    sites.push(site);
                }
            }
        }
        sites.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(sites)
    }

    pub fn get(&self, id: &str) -> std::io::Result<Option<Site>> {
        if !valid_id(id) {
            return Ok(None);
        }
        let path = self.dir.join(id).join("site.json");
        match fs::read_to_string(path) {
            Ok(raw) => {
                let mut site: Site = match serde_json::from_str(&raw) {
                    Ok(site) => site,
                    Err(_) => return Ok(None),
                };
                site.built = self.dir.join(id).join("dist/index.html").is_file();
                Ok(Some(site))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub fn create(&self, draft: &Draft) -> Result<Site, String> {
        let name = draft.name.trim();
        if name.is_empty() {
            return Err("A site name is required.".into());
        }
        let _guard = self.lock.lock().expect("site lock");
        let id = unique_id(&self.dir, &slug(name));
        let site = Site {
            id: id.clone(),
            name: name.to_string(),
            client: draft.client.trim().to_string(),
            email: draft.email.trim().to_string(),
            tagline: "A careful local practice online.".into(),
            about: format!("{name} was scaffolded for a local business engagement."),
            phone: String::new(),
            location: String::new(),
            home: format!("Welcome to {name}."),
            services: "Describe the work.".into(),
            contact: "Write with the work you need.".into(),
            updated_at: now(),
            theme_mode: "light".into(),
            primary: "#171717".into(),
            font: String::new(),
            spacing: String::new(),
            align: String::new(),
            built: false,
        };
        self.write(&site).map_err(|err| err.to_string())?;
        Ok(site)
    }

    pub fn save(&self, id: &str, mut site: Site) -> Result<Option<Site>, String> {
        if !valid_id(id) {
            return Ok(None);
        }
        let _guard = self.lock.lock().expect("site lock");
        if !self.dir.join(id).join("site.json").is_file() {
            return Ok(None);
        }
        if site.name.trim().is_empty() {
            return Err("A site name is required.".into());
        }
        site.id = id.to_string();
        site.name = site.name.trim().to_string();
        site.updated_at = now();
        self.write(&site).map_err(|err| err.to_string())?;
        site.built = self.dir.join(id).join("dist/index.html").is_file();
        Ok(Some(site))
    }

    pub fn files(&self, id: &str) -> Result<Vec<String>, String> {
        if !valid_id(id) {
            return Err("Unknown site.".into());
        }
        let root = self.dir.join(id);
        if !root.join("site.json").is_file() {
            return Err("Unknown site.".into());
        }
        let mut files = vec!["hugo.toml".into(), "site.json".into()];
        let content = root.join("content");
        if let Ok(entries) = fs::read_dir(content) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(".md") {
                    files.push(format!("content/{name}"));
                }
            }
        }
        files.sort();
        Ok(files)
    }

    pub fn read_file(&self, id: &str, rel: &str) -> Result<Option<String>, String> {
        let path = self.safe_file(id, rel)?;
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    pub fn write_file(&self, id: &str, rel: &str, body: &str) -> Result<Option<Site>, String> {
        let path = self.safe_file(id, rel)?;
        let Some(mut site) = self.get(id).map_err(|err| err.to_string())? else {
            return Ok(None);
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        fs::write(&path, body).map_err(|err| err.to_string())?;
        if rel == "site.json" {
            site = serde_json::from_str(body).map_err(|err| err.to_string())?;
            site.id = id.to_string();
        } else if let Some(field) = content_field(rel) {
            let text = strip_front_matter(body);
            match field {
                "home" => site.home = text,
                "services" => site.services = text,
                "about" => site.about = text,
                "contact" => site.contact = text,
                _ => {}
            }
        }
        let saved = self.save(id, site)?;
        if rel == "hugo.toml" {
            fs::write(&path, body).map_err(|err| err.to_string())?;
        }
        Ok(saved)
    }

    pub fn fields(&self, id: &str) -> Result<Vec<Field>, String> {
        let Some(site) = self.get(id).map_err(|err| err.to_string())? else {
            return Err("Unknown site.".into());
        };
        Ok(field_list(&site))
    }

    pub fn get_field(&self, id: &str, name: &str) -> Result<String, String> {
        let Some(site) = self.get(id).map_err(|err| err.to_string())? else {
            return Err("Unknown site.".into());
        };
        field_value(&site, name).ok_or_else(|| format!("Unknown field: {name}"))
    }

    pub fn set_field(&self, id: &str, name: &str, value: &str) -> Result<Site, String> {
        let Some(mut site) = self.get(id).map_err(|err| err.to_string())? else {
            return Err("Unknown site.".into());
        };
        apply_field(&mut site, name, value)?;
        self.save(id, site)?
            .ok_or_else(|| "Unknown site.".to_string())
    }

    pub fn build(&self, id: &str) -> Result<Site, String> {
        if !valid_id(id) {
            return Err("Unknown site.".into());
        }
        let _guard = self.lock.lock().expect("site lock");
        let root = self.dir.join(id);
        if !root.join("site.json").is_file() {
            return Err("Unknown site.".into());
        }
        self.ensure_template(&root).map_err(|err| err.to_string())?;
        let staging = root.join("dist.next");
        let dist = root.join("dist");
        let _ = fs::remove_dir_all(&staging);
        fs::create_dir_all(&staging).map_err(|err| err.to_string())?;
        let hugo = hugo_bin();
        let output = Command::new(&hugo)
            .arg("--source")
            .arg(&root)
            .arg("--destination")
            .arg(&staging)
            .arg("--cleanDestinationDir")
            .output()
            .map_err(|err| {
                let _ = fs::remove_dir_all(&staging);
                if err.kind() == std::io::ErrorKind::NotFound {
                    "Hugo is not installed on this host.".to_string()
                } else {
                    err.to_string()
                }
            })?;
        if !output.status.success() {
            let _ = fs::remove_dir_all(&staging);
            let detail = String::from_utf8_lossy(&output.stderr);
            let detail = detail.trim();
            return Err(if detail.is_empty() {
                "The build failed.".into()
            } else {
                format!("The build failed. {detail}")
            });
        }
        if !staging.join("index.html").is_file() {
            let _ = fs::remove_dir_all(&staging);
            return Err("The build wrote no preview.".into());
        }
        let backup = root.join("dist.prev");
        let _ = fs::remove_dir_all(&backup);
        if dist.exists() {
            fs::rename(&dist, &backup).map_err(|err| err.to_string())?;
        }
        if let Err(err) = fs::rename(&staging, &dist) {
            if backup.exists() {
                let _ = fs::rename(&backup, &dist);
            }
            let _ = fs::remove_dir_all(&staging);
            return Err(err.to_string());
        }
        let _ = fs::remove_dir_all(&backup);
        drop(_guard);
        self.get(id)
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "Unknown site.".into())
    }

    pub fn preview(&self, id: &str, rel: &str) -> std::io::Result<Option<PreviewFile>> {
        if !valid_id(id) {
            return Ok(None);
        }
        let dist = self.dir.join(id).join("dist");
        if !dist.join("index.html").is_file() {
            return Ok(None);
        }
        let path = preview_path(&dist, rel)?;
        if path.is_dir() {
            let index = path.join("index.html");
            return read_preview(&index);
        }
        if path.is_file() {
            return read_preview(&path);
        }
        let nested = dist.join(rel.trim_matches('/')).join("index.html");
        if nested.is_file() {
            return read_preview(&nested);
        }
        Ok(None)
    }

    fn safe_file(&self, id: &str, rel: &str) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err("Unknown site.".into());
        }
        let allowed = rel == "hugo.toml"
            || rel == "site.json"
            || (rel.starts_with("content/")
                && rel.ends_with(".md")
                && !rel.contains("..")
                && rel.matches('/').count() == 1);
        if !allowed {
            return Err("That file is outside the site source.".into());
        }
        Ok(self.dir.join(id).join(rel))
    }

    fn write(&self, site: &Site) -> std::io::Result<()> {
        let root = self.dir.join(&site.id);
        fs::create_dir_all(root.join("content"))?;
        self.ensure_template(&root)?;
        let stored = Site {
            built: false,
            ..site.clone()
        };
        fs::write(root.join("site.json"), serde_json::to_vec_pretty(&stored)?)?;
        fs::write(root.join("hugo.toml"), hugo_toml(site))?;
        fs::write(
            root.join("content/_index.md"),
            format!("+++\ntitle = \"Home\"\n+++\n\n{}\n", site.home),
        )?;
        fs::write(
            root.join("content/services.md"),
            format!("+++\ntitle = \"Services\"\n+++\n\n{}\n", site.services),
        )?;
        fs::write(
            root.join("content/about.md"),
            format!("+++\ntitle = \"About\"\n+++\n\n{}\n", site.about),
        )?;
        fs::write(
            root.join("content/contact.md"),
            format!("+++\ntitle = \"Contact\"\n+++\n\n{}\n", site.contact),
        )?;
        Ok(())
    }

    fn ensure_template(&self, root: &Path) -> std::io::Result<()> {
        if !self.templates.join("layouts/index.html").is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "The Hugo template is missing.",
            ));
        }
        for name in ["layouts", "static", "archetypes"] {
            let from = self.templates.join(name);
            if from.is_dir() {
                copy_tree(&from, &root.join(name))?;
            }
        }
        Ok(())
    }
}

fn field_list(site: &Site) -> Vec<Field> {
    FIELDS
        .iter()
        .map(|(name, desc)| Field {
            name: (*name).into(),
            desc: (*desc).into(),
            value: field_value(site, name).unwrap_or_default(),
        })
        .collect()
}

const FIELDS: &[(&str, &str)] = &[
    ("title", "Site title"),
    ("tagline", "Tagline"),
    ("home", "Home intro"),
    ("about", "About"),
    ("services", "Services"),
    ("contact", "Contact note"),
    ("email", "Contact email"),
    ("phone", "Contact phone"),
    ("location", "Address"),
    ("mode", "Theme mode"),
    ("primary", "Primary color"),
    ("font", "Body font"),
    ("spacing", "Layout spacing"),
    ("align", "Hero align"),
];

fn field_value(site: &Site, name: &str) -> Option<String> {
    Some(match normalize_field(name)? {
        "title" => site.name.clone(),
        "tagline" => site.tagline.clone(),
        "home" => site.home.clone(),
        "about" => site.about.clone(),
        "services" => site.services.clone(),
        "contact" => site.contact.clone(),
        "email" => site.email.clone(),
        "phone" => site.phone.clone(),
        "location" => site.location.clone(),
        "mode" => site.theme_mode.clone(),
        "primary" => site.primary.clone(),
        "font" => site.font.clone(),
        "spacing" => site.spacing.clone(),
        "align" => site.align.clone(),
        _ => return None,
    })
}

fn apply_field(site: &mut Site, name: &str, value: &str) -> Result<(), String> {
    match normalize_field(name) {
        Some("title") => {
            if value.trim().is_empty() {
                return Err("A site name is required.".into());
            }
            site.name = value.trim().to_string();
        }
        Some("tagline") => site.tagline = value.to_string(),
        Some("home") => site.home = value.to_string(),
        Some("about") => site.about = value.to_string(),
        Some("services") => site.services = value.to_string(),
        Some("contact") => site.contact = value.to_string(),
        Some("email") => site.email = value.to_string(),
        Some("phone") => site.phone = value.to_string(),
        Some("location") => site.location = value.to_string(),
        Some("mode") => site.theme_mode = value.to_string(),
        Some("primary") => site.primary = value.to_string(),
        Some("font") => site.font = value.to_string(),
        Some("spacing") => site.spacing = value.to_string(),
        Some("align") => site.align = value.to_string(),
        _ => return Err(format!("Unknown field: {name}")),
    }
    Ok(())
}

fn normalize_field(name: &str) -> Option<&'static str> {
    Some(match name {
        "title" | "name" => "title",
        "tagline" | "params.tagline" => "tagline",
        "home" | "intro" | "params.intro" => "home",
        "about" | "params.about" => "about",
        "services" => "services",
        "contact" => "contact",
        "email" | "params.contact.email" => "email",
        "phone" | "params.contact.phone" => "phone",
        "location" | "address" | "params.contact.address" => "location",
        "mode" | "theme" | "params.theme.mode" => "mode",
        "primary" | "params.colors.primary" => "primary",
        "font" | "params.typography.font" => "font",
        "spacing" | "params.layout.spacing" => "spacing",
        "align" | "params.layout.align" => "align",
        _ => return None,
    })
}

fn hugo_toml(site: &Site) -> String {
    let mode = if site.theme_mode.is_empty() {
        "light"
    } else {
        site.theme_mode.as_str()
    };
    let primary = if site.primary.is_empty() {
        "#171717"
    } else {
        site.primary.as_str()
    };
    format!(
        "title = \"{}\"\nbaseURL = \"/preview/{}/\"\nlanguageCode = \"en-us\"\ndisableKinds = [\"taxonomy\", \"term\", \"RSS\", \"sitemap\"]\npublishDir = \"dist\"\ncanonifyURLs = false\nrelativeURLs = false\n\n[params]\n  tagline = \"{}\"\n  intro = \"{}\"\n  about = \"{}\"\n  description = \"{}\"\n\n[[params.services]]\n  name = \"Services\"\n  summary = \"{}\"\n\n[params.contact]\n  email = \"{}\"\n  phone = \"{}\"\n  address = \"{}\"\n\n[params.theme]\n  mode = \"{}\"\n\n[params.colors]\n  primary = \"{}\"\n\n[params.typography]\n  font = \"{}\"\n\n[params.layout]\n  spacing = \"{}\"\n  align = \"{}\"\n\n[[menu.main]]\n  name = \"Home\"\n  url = \"/\"\n  weight = 1\n\n[[menu.main]]\n  name = \"Services\"\n  url = \"/services/\"\n  weight = 2\n\n[[menu.main]]\n  name = \"About\"\n  url = \"/about/\"\n  weight = 3\n\n[[menu.main]]\n  name = \"Contact\"\n  url = \"/contact/\"\n  weight = 4\n",
        toml_escape(&site.name),
        site.id,
        toml_escape(&site.tagline),
        toml_escape(&site.home),
        toml_escape(&site.about),
        toml_escape(&site.tagline),
        toml_escape(&site.services),
        toml_escape(&site.email),
        toml_escape(&site.phone),
        toml_escape(&site.location),
        toml_escape(mode),
        toml_escape(primary),
        toml_escape(&site.font),
        toml_escape(&site.spacing),
        toml_escape(&site.align),
    )
}

fn toml_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn preview_path(dist: &Path, rel: &str) -> std::io::Result<PathBuf> {
    let rel = rel.trim_matches('/');
    if rel.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "That preview path is outside the site.",
        ));
    }
    if rel.is_empty() {
        return Ok(dist.join("index.html"));
    }
    Ok(dist.join(rel))
}

fn read_preview(path: &Path) -> std::io::Result<Option<PreviewFile>> {
    match fs::read(path) {
        Ok(body) => Ok(Some(PreviewFile {
            content_type: content_type(path),
            body,
        })),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn content_type(path: &Path) -> String {
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
    .into()
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

fn template_root() -> PathBuf {
    if let Ok(path) = std::env::var("HUGO_TEMPLATE_ROOT") {
        return PathBuf::from(path);
    }
    let candidates = [
        PathBuf::from("templates/hugo-master"),
        PathBuf::from("../templates/hugo-master"),
        PathBuf::from("../../templates/hugo-master"),
        PathBuf::from("/app/templates/hugo-master"),
    ];
    candidates
        .into_iter()
        .find(|path| path.join("layouts/index.html").is_file())
        .unwrap_or_else(|| PathBuf::from("templates/hugo-master"))
}

fn hugo_bin() -> PathBuf {
    std::env::var("HUGO_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("hugo"))
}

fn content_field(rel: &str) -> Option<&'static str> {
    match rel {
        "content/_index.md" => Some("home"),
        "content/services.md" => Some("services"),
        "content/about.md" => Some("about"),
        "content/contact.md" => Some("contact"),
        _ => None,
    }
}

fn strip_front_matter(body: &str) -> String {
    let trimmed = body.trim_start();
    if let Some(rest) = trimmed.strip_prefix("+++") {
        if let Some(end) = rest.find("+++") {
            return rest[end + 3..].trim().to_string();
        }
    }
    body.trim().to_string()
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "site".into()
    } else {
        out
    }
}

fn unique_id(dir: &Path, base: &str) -> String {
    let mut id = base.to_string();
    let mut n = 2;
    while dir.join(&id).exists() {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().to_path_buf()).unwrap();
        (dir, store)
    }

    fn draft() -> Draft {
        Draft {
            name: "North Studio".into(),
            client: "Ada".into(),
            email: "ada@example.com".into(),
        }
    }

    #[test]
    fn creates_a_site_and_preview() {
        let (dir, store) = store();
        let site = store.create(&draft()).unwrap();
        assert_eq!(site.id, "north-studio");
        assert!(dir.path().join("north-studio/hugo.toml").is_file());
        assert!(dir.path().join("north-studio/layouts/index.html").is_file());
        let files = store.files(&site.id).unwrap();
        assert!(files.iter().any(|file| file == "content/_index.md"));
        let hugo = Command::new("hugo")
            .arg("--source")
            .arg(dir.path().join("north-studio"))
            .arg("--destination")
            .arg(dir.path().join("north-studio/hugo-read"))
            .output()
            .unwrap();
        assert!(hugo.status.success(), "{}", String::from_utf8_lossy(&hugo.stderr));
        store
            .write_file(
                &site.id,
                "content/_index.md",
                "+++\ntitle = \"Home\"\n+++\n\nA quieter home page.\n",
            )
            .unwrap();
        let saved = store.get(&site.id).unwrap().unwrap();
        assert_eq!(saved.home, "A quieter home page.");
        let built = store.build(&site.id).unwrap();
        assert!(built.built);
        let preview = store.preview(&site.id, "").unwrap().unwrap();
        let html = String::from_utf8(preview.body).unwrap();
        assert!(html.contains("North Studio"));
        assert!(html.contains("A quieter home page."));
        let css = store.preview(&site.id, "css/site.css").unwrap().unwrap();
        assert!(css.content_type.starts_with("text/css"));
    }

    #[test]
    fn failed_build_keeps_the_previous_preview() {
        let (dir, store) = store();
        let site = store.create(&draft()).unwrap();
        store.build(&site.id).unwrap();
        let first = fs::read_to_string(dir.path().join("north-studio/dist/index.html")).unwrap();
        fs::write(dir.path().join("north-studio/hugo.toml"), "this is not valid toml [[[").unwrap();
        let err = store.build(&site.id).unwrap_err();
        assert!(err.contains("failed") || err.contains("Hugo") || err.contains("toml") || err.contains("error"));
        let again = fs::read_to_string(dir.path().join("north-studio/dist/index.html")).unwrap();
        assert_eq!(first, again);
    }

    #[test]
    fn set_then_get_a_field() {
        let (_dir, store) = store();
        let site = store.create(&draft()).unwrap();
        store.set_field(&site.id, "tagline", "Harbor Cafe").unwrap();
        assert_eq!(store.get_field(&site.id, "tagline").unwrap(), "Harbor Cafe");
        let names: Vec<_> = store.fields(&site.id).unwrap().into_iter().map(|field| field.name).collect();
        assert!(names.iter().any(|name| name == "tagline"));
        store.build(&site.id).unwrap();
        let html = String::from_utf8(store.preview(&site.id, "").unwrap().unwrap().body).unwrap();
        assert!(html.contains("Harbor Cafe"));
    }
}
