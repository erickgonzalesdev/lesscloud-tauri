use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const KEYWORDS: [&str; 5] = ["TODO", "DONE", "NEXT", "WAITING", "CANCELLED"];

#[derive(Debug, Clone, Serialize)]
pub struct Heading {
    pub id: String,
    pub level: usize,
    pub todo: String,
    pub priority: String,
    pub title: String,
    pub tags: Vec<String>,
    pub body: String,
    pub source: String,
    pub file: String,
    pub children: Vec<Heading>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagCount {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Outline {
    pub roots: Vec<Heading>,
    pub tags: Vec<TagCount>,
}

#[derive(Debug, Clone)]
struct Node {
    id: String,
    level: usize,
    todo: String,
    priority: String,
    title: String,
    tags: Vec<String>,
    body: String,
    head_start: usize,
    body_end: usize,
    subtree_end: usize,
    file: usize,
    children: Vec<Node>,
}

struct SourceFile {
    name: String,
    path: PathBuf,
    source: String,
}

pub struct Store {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    pub fn open(dir: PathBuf, seed: Option<&Path>) -> std::io::Result<Self> {
        fs::create_dir_all(&dir)?;
        let empty = fs::read_dir(&dir)?
            .filter_map(Result::ok)
            .all(|entry| entry.path().extension().and_then(|ext| ext.to_str()) != Some("org"));
        if empty {
            if let Some(seed) = seed {
                if seed.is_dir() {
                    for entry in fs::read_dir(seed)? {
                        let entry = entry?;
                        let path = entry.path();
                        if path.extension().and_then(|ext| ext.to_str()) == Some("org") {
                            if let Some(name) = path.file_name() {
                                fs::copy(&path, dir.join(name))?;
                            }
                        }
                    }
                }
            }
        }
        Ok(Self {
            dir,
            lock: Mutex::new(()),
        })
    }

    pub fn outline(&self) -> std::io::Result<Outline> {
        let _guard = self.lock.lock().expect("org lock");
        let files = self.load()?;
        let roots = forest(&files);
        let mut tags = HashMap::new();
        walk_tags(&roots, &mut tags);
        let mut tags: Vec<TagCount> = tags
            .into_iter()
            .map(|(name, count)| TagCount { name, count })
            .collect();
        tags.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Outline {
            roots: roots.iter().map(Heading::from).collect(),
            tags,
        })
    }

    pub fn heading(&self, id: &str) -> std::io::Result<Option<Heading>> {
        let outline = self.outline()?;
        Ok(find_heading(&outline.roots, id).cloned())
    }

    pub fn update(&self, id: &str, raw: &str) -> Result<(), String> {
        let _guard = self.lock.lock().expect("org lock");
        let files = self.load().map_err(|err| err.to_string())?;
        let roots = forest(&files);
        let Some(node) = find_node(&roots, id) else {
            return Err("That heading is not in the outline.".into());
        };
        let raw = normalize_edit(raw, node.level)?;
        let file = &files[node.file];
        let next = format!(
            "{}{}{}",
            &file.source[..node.head_start],
            raw,
            &file.source[node.subtree_end..]
        );
        write_atomic(&file.path, &next).map_err(|err| err.to_string())
    }

    pub fn insert(&self, parent: Option<&str>, raw: &str) -> Result<String, String> {
        let _guard = self.lock.lock().expect("org lock");
        let mut files = self.load().map_err(|err| err.to_string())?;
        let raw = raw.replace("\r\n", "\n");
        let raw = raw.trim();
        if raw.is_empty() || heading_level(raw.lines().next().unwrap_or("")).is_none() {
            return Err("Start with a heading, like * Title.".into());
        }
        if raw.len() > 200_000 {
            return Err("That heading is too long.".into());
        }
        let roots = forest(&files);
        if let Some(parent_id) = parent.filter(|id| !id.is_empty()) {
            let Some(node) = find_node(&roots, parent_id) else {
                return Err("That heading is not in the outline.".into());
            };
            let shifted = relevel(raw, node.level + 1)?;
            let file = &mut files[node.file];
            let insert_at = node.subtree_end;
            let mut next = String::new();
            next.push_str(&file.source[..insert_at]);
            if !next.ends_with('\n') {
                next.push('\n');
            }
            next.push_str(&shifted);
            if !shifted.ends_with('\n') {
                next.push('\n');
            }
            next.push_str(&file.source[insert_at..]);
            write_atomic(&file.path, &next).map_err(|err| err.to_string())?;
        } else {
            let shifted = relevel(raw, 1)?;
            let title = shifted
                .lines()
                .next()
                .and_then(|line| heading_level(line).map(|(_, rest)| parse_headline(rest).2))
                .unwrap_or_else(|| "untitled".into());
            let name = unique_file(&self.dir, &slug(&title));
            let path = self.dir.join(format!("{name}.org"));
            let mut body = shifted;
            if !body.ends_with('\n') {
                body.push('\n');
            }
            write_atomic(&path, &body).map_err(|err| err.to_string())?;
        }
        let files = self.load().map_err(|err| err.to_string())?;
        let roots = forest(&files);
        first_new_id(&roots, raw).ok_or_else(|| "The heading was written but could not be found.".into())
    }

    fn load(&self) -> std::io::Result<Vec<SourceFile>> {
        let mut paths: Vec<PathBuf> = fs::read_dir(&self.dir)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("org"))
            .collect();
        paths.sort();
        let mut files = Vec::new();
        for path in paths {
            let source = fs::read_to_string(&path)?.replace("\r\n", "\n");
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("outline.org")
                .to_string();
            files.push(SourceFile { name, path, source });
        }
        Ok(files)
    }
}

impl From<&Node> for Heading {
    fn from(node: &Node) -> Self {
        Heading {
            id: node.id.clone(),
            level: node.level,
            todo: node.todo.clone(),
            priority: node.priority.clone(),
            title: node.title.clone(),
            tags: node.tags.clone(),
            body: node.body.clone(),
            source: String::new(),
            file: String::new(),
            children: node.children.iter().map(Heading::from).collect(),
        }
    }
}

fn forest(files: &[SourceFile]) -> Vec<Node> {
    let mut roots = Vec::new();
    for (index, file) in files.iter().enumerate() {
        roots.extend(parse_file(index, &file.name, &file.source));
    }
    let mut used = HashMap::<String, usize>::new();
    assign_ids(&mut roots, "", &files, &mut used);
    roots
}

fn parse_file(file: usize, name: &str, source: &str) -> Vec<Node> {
    let mut roots: Vec<Node> = Vec::new();
    let mut stack: Vec<Node> = Vec::new();
    let mut saw_heading = false;
    for (start, line) in line_spans(source) {
        let Some((level, rest)) = heading_level(line) else {
            continue;
        };
        saw_heading = true;
        let (todo, priority, title, tags) = parse_headline(rest);
        let node = Node {
            id: String::new(),
            level,
            todo,
            priority,
            title,
            tags,
            body: String::new(),
            head_start: start,
            body_end: source.len(),
            subtree_end: source.len(),
            file,
            children: Vec::new(),
        };
        while stack.last().is_some_and(|top| top.level >= level) {
            close_node(&mut stack, &mut roots, start);
        }
        stack.push(node);
    }
    while !stack.is_empty() {
        close_node(&mut stack, &mut roots, source.len());
    }
    if !saw_heading && !source.trim().is_empty() {
        let title = name.trim_end_matches(".org").to_string();
        roots.push(Node {
            id: String::new(),
            level: 1,
            todo: String::new(),
            priority: String::new(),
            title,
            tags: Vec::new(),
            body: source.trim().to_string(),
            head_start: 0,
            body_end: source.len(),
            subtree_end: source.len(),
            file,
            children: Vec::new(),
        });
    }
    finish_bodies(&mut roots, source);
    roots
}

fn close_node(stack: &mut Vec<Node>, roots: &mut Vec<Node>, end: usize) {
    let mut node = stack.pop().expect("stack");
    node.subtree_end = end;
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else {
        roots.push(node);
    }
}

fn finish_bodies(nodes: &mut [Node], source: &str) {
    for node in nodes {
        node.body_end = node
            .children
            .first()
            .map(|child| child.head_start)
            .unwrap_or(node.subtree_end);
        let raw = &source[node.head_start..node.body_end.min(source.len())];
        let body = raw.split_once('\n').map(|(_, rest)| rest).unwrap_or("");
        node.body = split_props(body);
        finish_bodies(&mut node.children, source);
    }
}

fn assign_ids(
    nodes: &mut [Node],
    parent_id: &str,
    files: &[SourceFile],
    used: &mut HashMap<String, usize>,
) {
    for node in nodes {
        let props_id = custom_id(files, node);
        let base = if let Some(id) = props_id {
            id
        } else if parent_id.is_empty() {
            slug(&node.title)
        } else {
            format!("{parent_id}~{}", slug(&node.title))
        };
        let mut id = base.clone();
        if used.contains_key(&id) {
            let mut n = 2;
            loop {
                let candidate = format!("{base}-{n}");
                if !used.contains_key(&candidate) {
                    id = candidate;
                    break;
                }
                n += 1;
            }
        }
        used.insert(id.clone(), 1);
        node.id = id.clone();
        assign_ids(&mut node.children, &id, files, used);
    }
}

fn custom_id(files: &[SourceFile], node: &Node) -> Option<String> {
    let source = &files[node.file].source;
    let raw = source.get(node.head_start..node.body_end)?;
    let body = raw.split_once('\n')?.1;
    let mut lines = body.lines().skip_while(|line| line.trim().is_empty());
    if lines.next()?.trim() != ":PROPERTIES:" {
        return None;
    }
    for line in lines {
        let trimmed = line.trim();
        if trimmed == ":END:" {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix(":CUSTOM_ID:") {
            let id = rest.trim().trim_end_matches(':').trim();
            if valid_custom_id(id) {
                return Some(id.to_string());
            }
        }
    }
    None
}

fn split_props(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let mut i = 0;
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }
    if i >= lines.len() || lines[i].trim() != ":PROPERTIES:" {
        return body.trim_matches('\n').to_string();
    }
    let mut j = i + 1;
    while j < lines.len() && lines[j].trim() != ":END:" {
        j += 1;
    }
    if j >= lines.len() {
        return body.trim_matches('\n').to_string();
    }
    lines[j + 1..].join("\n").trim_matches('\n').to_string()
}

fn line_spans(source: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = 0;
    for line in source.split_inclusive('\n') {
        let text = line.strip_suffix('\n').unwrap_or(line);
        out.push((start, text));
        start += line.len();
    }
    out
}

fn heading_level(line: &str) -> Option<(usize, &str)> {
    let stars = line.chars().take_while(|ch| *ch == '*').count();
    if stars == 0 {
        return None;
    }
    let rest = &line[stars..];
    if !(rest.starts_with(' ') || rest.starts_with('\t')) {
        return None;
    }
    Some((stars, rest.trim()))
}

fn parse_headline(rest: &str) -> (String, String, String, Vec<String>) {
    let mut rest = rest.trim();
    let mut todo = String::new();
    if let Some((word, after)) = rest.split_once(char::is_whitespace) {
        if KEYWORDS.contains(&word) {
            todo = word.to_string();
            rest = after.trim();
        }
    } else if KEYWORDS.contains(&rest) {
        todo = rest.to_string();
        rest = "";
    }
    let mut priority = String::new();
    if rest.starts_with("[#") && rest.len() >= 4 && rest.as_bytes()[3] == b']' {
        priority = rest[2..3].to_ascii_uppercase();
        rest = rest[4..].trim();
    }
    let mut title = rest.to_string();
    let mut tags = Vec::new();
    if rest.ends_with(':') {
        let (before, last) = match rest.rsplit_once(' ') {
            Some((before, last)) => (before, last),
            None => ("", rest),
        };
        if let Some(parsed) = tag_token(last) {
            tags = parsed;
            title = before.trim().to_string();
        }
    }
    (todo, priority, title, tags)
}

fn tag_token(token: &str) -> Option<Vec<String>> {
    if token.len() < 3 || !token.starts_with(':') || !token.ends_with(':') {
        return None;
    }
    let parts: Vec<&str> = token[1..token.len() - 1].split(':').collect();
    if parts.is_empty() || parts.iter().any(|part| part.is_empty() || !tag_chars(part)) {
        return None;
    }
    Some(parts.into_iter().map(str::to_string).collect())
}

fn tag_chars(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_')
}

fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in title.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "node".into()
    } else {
        out
    }
}

fn valid_custom_id(id: &str) -> bool {
    !id.is_empty()
        && !id.contains('/')
        && id
            .chars()
            .all(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == '~')
}

fn find_node<'a>(nodes: &'a [Node], id: &str) -> Option<&'a Node> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = find_node(&node.children, id) {
            return Some(found);
        }
    }
    None
}

fn find_heading<'a>(nodes: &'a [Heading], id: &str) -> Option<&'a Heading> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = find_heading(&node.children, id) {
            return Some(found);
        }
    }
    None
}

fn walk_tags(nodes: &[Node], tags: &mut HashMap<String, usize>) {
    for node in nodes {
        for tag in &node.tags {
            *tags.entry(tag.clone()).or_insert(0) += 1;
        }
        walk_tags(&node.children, tags);
    }
}

fn normalize_edit(raw: &str, level: usize) -> Result<String, String> {
    let raw = raw.replace("\r\n", "\n");
    let raw = raw.trim_end_matches('\n').to_string() + "\n";
    if raw.len() > 200_000 {
        return Err("That heading is too long.".into());
    }
    let first = raw.lines().next().unwrap_or("");
    let Some((found, _)) = heading_level(first) else {
        return Err("Start with a heading, like * Title.".into());
    };
    if found != level {
        return Err("Keep the same number of stars on the first line.".into());
    }
    for line in raw.lines().skip(1) {
        if let Some((child, _)) = heading_level(line) {
            if child <= level {
                return Err("A heading in this text is at the same level or above. Write it from the parent.".into());
            }
        }
    }
    Ok(raw)
}

fn relevel(raw: &str, target: usize) -> Result<String, String> {
    let first = raw.lines().next().unwrap_or("");
    let Some((level, _)) = heading_level(first) else {
        return Err("Start with a heading, like * Title.".into());
    };
    let delta = target as isize - level as isize;
    let mut out = String::new();
    for line in raw.lines() {
        if let Some((stars, _)) = heading_level(line) {
            let next = stars as isize + delta;
            if next < 1 {
                return Err("A heading in this text is at the same level or above. Write it from the parent.".into());
            }
            out.push_str(&"*".repeat(next as usize));
            out.push_str(&line[stars..]);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    Ok(out)
}

fn unique_file(dir: &Path, base: &str) -> String {
    let mut name = base.to_string();
    let mut n = 2;
    while dir.join(format!("{name}.org")).exists() {
        name = format!("{base}-{n}");
        n += 1;
    }
    name
}

fn first_new_id(nodes: &[Node], raw: &str) -> Option<String> {
    let title = raw
        .lines()
        .next()
        .and_then(|line| heading_level(line).map(|(_, rest)| parse_headline(rest).2))?;
    find_title(nodes, &title)
}

fn find_title(nodes: &[Node], title: &str) -> Option<String> {
    for node in nodes {
        if node.title == title {
            return Some(node.id.clone());
        }
        if let Some(found) = find_title(&node.children, title) {
            return Some(found);
        }
    }
    None
}

fn write_atomic(path: &Path, contents: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("org.tmp");
    fs::write(&tmp, contents)?;
    fs::rename(tmp, path)
}

pub fn source_of(store: &Store, id: &str) -> Result<String, String> {
    let _guard = store.lock.lock().expect("org lock");
    let files = store.load().map_err(|err| err.to_string())?;
    let roots = forest(&files);
    let Some(node) = find_node(&roots, id) else {
        return Err("That heading is not in the outline.".into());
    };
    let source = &files[node.file].source;
    Ok(source[node.head_start..node.subtree_end].trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_sample_outline() {
        let dir = tempfile::tempdir().unwrap();
        let seed = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../storage/org");
        let store = Store::open(dir.path().to_path_buf(), Some(&seed)).unwrap();
        let outline = store.outline().unwrap();
        assert!(outline.roots.iter().any(|node| node.id == "outline"));
        let heading = store.heading("outline").unwrap().unwrap();
        assert!(heading.body.contains("expanding"));
        let source = source_of(&store, "outline").unwrap();
        assert!(source.starts_with("* The outline is the interface"));
        store
            .update("outline", &source.replace("expanding", "opening"))
            .unwrap();
        let heading = store.heading("outline").unwrap().unwrap();
        assert!(heading.body.contains("opening"));
    }
}
