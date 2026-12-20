use crate::org::{self, Heading, Outline, Store as OrgStore};
use crate::progress::Store as ProgressStore;
use crate::sites::{Draft, Site, Store as SiteStore};
use crate::songs::Store as SongStore;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct Workshop {
    pub org: OrgStore,
    pub sites: SiteStore,
    pub songs: SongStore,
    pub progress: ProgressStore,
}

impl Workshop {
    pub fn open(data: PathBuf, org_seed: Option<&Path>) -> std::io::Result<Self> {
        std::fs::create_dir_all(&data)?;
        Ok(Self {
            org: OrgStore::open(data.join("org"), org_seed)?,
            sites: SiteStore::open(data.join("sites"))?,
            songs: SongStore::open(data.join("songs"))?,
            progress: ProgressStore::open(data.join("trainer.json"))?,
        })
    }

    pub fn outline(&self) -> std::io::Result<Outline> {
        self.org.outline()
    }

    pub fn heading(&self, id: &str) -> Result<Option<(Heading, String)>, String> {
        let Some(mut heading) = self.org.heading(id).map_err(|err| err.to_string())? else {
            return Ok(None);
        };
        let source = org::source_of(&self.org, id)?;
        heading.source = source.clone();
        Ok(Some((heading, source)))
    }
}

pub fn data_dir(env_name: &str, fallback: PathBuf) -> PathBuf {
    std::env::var(env_name).map(PathBuf::from).unwrap_or(fallback)
}

pub fn org_seed() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("storage/org"),
        PathBuf::from("../storage/org"),
        PathBuf::from("/app/storage/org"),
    ];
    candidates.into_iter().find(|path| path.is_dir())
}

pub type SiteDraft = Draft;
pub type SiteRecord = Site;
pub type Json = Value;
