use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongRecord {
    pub id: String,
    pub song: Value,
}

pub struct Store {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    pub fn open(dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&dir)?;
        let store = Self {
            dir,
            lock: Mutex::new(()),
        };
        if store.list()?.is_empty() {
            store.save("current", default_song())?;
        }
        Ok(store)
    }

    pub fn list(&self) -> std::io::Result<Vec<SongRecord>> {
        let _guard = self.lock.lock().expect("song lock");
        let mut songs = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let id = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or("").to_string();
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(song) = serde_json::from_str::<Value>(&raw) {
                    songs.push(SongRecord { id, song });
                }
            }
        }
        songs.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(songs)
    }

    pub fn get(&self, id: &str) -> std::io::Result<Option<Value>> {
        if !valid_id(id) {
            return Ok(None);
        }
        match fs::read_to_string(self.dir.join(format!("{id}.json"))) {
            Ok(raw) => Ok(serde_json::from_str(&raw).ok()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub fn save(&self, id: &str, song: Value) -> std::io::Result<Value> {
        let id = if valid_id(id) { id.to_string() } else { "current".into() };
        let _guard = self.lock.lock().expect("song lock");
        let song = normalize(song);
        fs::write(self.dir.join(format!("{id}.json")), serde_json::to_vec_pretty(&song)?)?;
        Ok(song)
    }
}

pub fn default_song() -> Value {
    let mut rows = Vec::new();
    for _ in 0..64 {
        rows.push(vec![empty_step(), empty_step(), empty_step(), empty_step()]);
    }
    let bass = ["C-2", "C-2", "G-2", "C-2", "A#1", "A#1", "F-2", "G-2"];
    for (i, note) in bass.iter().enumerate() {
        rows[i * 8][0] = step(note, 1, 72);
        rows[i * 8 + 4][0] = step("OFF", 1, -1);
    }
    let lead = ["C-4", "E-4", "G-4", "C-5", "B-4", "G-4", "E-4", "D-4"];
    for (i, note) in lead.iter().enumerate() {
        rows[i * 4][1] = step(note, 0, 64);
    }
    json!({
        "name": "untitled",
        "bpm": 120,
        "lpb": 4,
        "tracks": 4,
        "editStep": 1,
        "octave": 4,
        "order": [0],
        "patterns": [{ "name": "00", "rows": rows }],
        "instruments": [
            { "name": "lead", "patch": lead_patch() },
            { "name": "bass", "patch": bass_patch() },
            { "name": "keys", "patch": keys_patch() },
            { "name": "pulse", "patch": pulse_patch() }
        ]
    })
}

fn empty_step() -> Value {
    json!({ "n": "", "i": -1, "v": -1, "fx": "" })
}

fn step(note: &str, ins: i32, vol: i32) -> Value {
    json!({ "n": note, "i": ins, "v": vol, "fx": "" })
}

fn lead_patch() -> Value {
    json!({
        "osc1.wave": "sawtooth", "osc1.freq": 220, "osc1.detune": 0, "osc1.level": 0.45,
        "osc2.wave": "square", "osc2.freq": 220, "osc2.detune": 7, "osc2.level": 0.28,
        "osc3.wave": "sine", "osc3.freq": 440, "osc3.detune": -5, "osc3.level": 0.18,
        "filter.type": "lowpass", "filter.cutoff": 1800, "filter.q": 0.7,
        "env.attack": 0.02, "env.decay": 0.15, "env.sustain": 0.7, "env.release": 0.25,
        "out.volume": 0.5
    })
}

fn bass_patch() -> Value {
    json!({
        "osc1.wave": "sawtooth", "osc1.freq": 220, "osc1.detune": 0, "osc1.level": 0.55,
        "osc2.wave": "square", "osc2.freq": 110, "osc2.detune": -4, "osc2.level": 0.32,
        "osc3.wave": "sine", "osc3.freq": 55, "osc3.detune": 0, "osc3.level": 0.22,
        "filter.type": "lowpass", "filter.cutoff": 720, "filter.q": 1.4,
        "env.attack": 0.008, "env.decay": 0.18, "env.sustain": 0.45, "env.release": 0.18,
        "out.volume": 0.55
    })
}

fn keys_patch() -> Value {
    json!({
        "osc1.wave": "triangle", "osc1.freq": 220, "osc1.detune": 0, "osc1.level": 0.4,
        "osc2.wave": "sine", "osc2.freq": 440, "osc2.detune": 3, "osc2.level": 0.22,
        "osc3.wave": "sine", "osc3.freq": 660, "osc3.detune": -3, "osc3.level": 0.12,
        "filter.type": "lowpass", "filter.cutoff": 2400, "filter.q": 0.6,
        "env.attack": 0.012, "env.decay": 0.22, "env.sustain": 0.35, "env.release": 0.4,
        "out.volume": 0.42
    })
}

fn pulse_patch() -> Value {
    json!({
        "osc1.wave": "square", "osc1.freq": 220, "osc1.detune": 0, "osc1.level": 0.28,
        "osc2.wave": "square", "osc2.freq": 220, "osc2.detune": 12, "osc2.level": 0.18,
        "osc3.wave": "triangle", "osc3.freq": 440, "osc3.detune": 0, "osc3.level": 0.08,
        "filter.type": "highpass", "filter.cutoff": 900, "filter.q": 0.8,
        "env.attack": 0.001, "env.decay": 0.06, "env.sustain": 0.05, "env.release": 0.08,
        "out.volume": 0.35
    })
}

fn normalize(mut song: Value) -> Value {
    if !song.is_object() {
        return default_song();
    }
    let bpm = song.get("bpm").and_then(Value::as_i64).unwrap_or(120).clamp(32, 255);
    let lpb = song.get("lpb").and_then(Value::as_i64).unwrap_or(4).clamp(1, 16);
    song["bpm"] = json!(bpm);
    song["lpb"] = json!(lpb);
    if song.get("patterns").and_then(Value::as_array).map(|rows| rows.is_empty()).unwrap_or(true) {
        return default_song();
    }
    song
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_and_saves_a_song() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().to_path_buf()).unwrap();
        let song = store.get("current").unwrap().unwrap();
        assert_eq!(song["bpm"], 120);
        assert_eq!(song["patterns"][0]["rows"][0][1]["n"], "C-4");
        let mut next = song.clone();
        next["bpm"] = json!(90);
        store.save("current", next).unwrap();
        assert_eq!(store.get("current").unwrap().unwrap()["bpm"], 90);
    }
}
