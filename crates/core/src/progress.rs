use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Store {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(Self {
            path,
            lock: Mutex::new(()),
        })
    }

    pub fn read(&self) -> std::io::Result<Value> {
        let _guard = self.lock.lock().expect("progress lock");
        match fs::read_to_string(&self.path) {
            Ok(raw) => Ok(serde_json::from_str(&raw).unwrap_or_else(|_| Value::Object(Map::new()))),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Value::Object(Map::new())),
            Err(err) => Err(err),
        }
    }

    pub fn write(&self, value: Value) -> std::io::Result<Value> {
        let _guard = self.lock.lock().expect("progress lock");
        let value = if value.is_object() {
            value
        } else {
            Value::Object(Map::new())
        };
        fs::write(&self.path, serde_json::to_vec_pretty(&value)?)?;
        Ok(value)
    }
}
