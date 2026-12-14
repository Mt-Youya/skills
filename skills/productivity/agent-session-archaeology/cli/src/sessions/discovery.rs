use super::registry::{contains as registered, load as registry};
use super::{
    agy,
    environment::Environment,
    extra,
    incremental::Inventory,
    magent,
    model::Session,
    parse::parse_file,
    stores::{self, StoreSpec},
};
use crate::storage::files;
use anyhow::{Context, Result};
use percent_encoding::percent_decode_str;
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub struct Discovery {
    pub sessions: Vec<Session>,
    pub diagnostics: Vec<Value>,
    pub registry: Value,
    pub project: PathBuf,
    pub unchanged: Vec<Value>,
    pub not_seen: Vec<Value>,
    pub incremental: bool,
    pub content_search: bool,
}

impl Discovery {
    pub(super) fn incomplete(&self) -> bool {
        self.diagnostics.iter().any(|d| d["reason"].is_string())
            || self
                .sessions
                .iter()
                .any(|s| !s.parse_errors.is_empty() || !s.read_to_eof)
            || self.registry["missing"]
                .as_array()
                .is_some_and(|v| !v.is_empty())
    }
    pub fn report(&self) -> Value {
        json!({"project":files::norm(&self.project.to_string_lossy()),"root":self.project,"sessions":self.sessions.iter().map(Session::row).collect::<Vec<_>>(),"unchanged":self.unchanged,"not_seen":self.not_seen,"incremental":self.incremental,"content_search":self.content_search,"diagnostics":self.diagnostics,"registry":self.registry,"incomplete":self.incomplete(),"semantic_review":"not_reviewed"})
    }
}

fn existing_files(root: &Path, diagnostics: &mut Vec<Value>) -> Vec<PathBuf> {
    if !root.exists() {
        return Vec::new();
    }
    match files::walk(root, 8) {
        Ok(files) => files,
        Err(error) => {
            diagnostics.push(json!({"path":root,"reason":error.to_string()}));
            Vec::new()
        }
    }
}

pub fn discover(
    environment: &Environment,
    project: &Path,
    content: bool,
    stores: &[StoreSpec],
) -> Result<Discovery> {
    discover_filtered(environment, project, content, stores, None, None)
}

pub fn scan(
    environment: &Environment,
    project: &Path,
    content: bool,
    stores: &[StoreSpec],
    since: Option<&Path>,
) -> Result<Discovery> {
    discover_filtered(environment, project, content, stores, None, since)
}

pub fn resolve(
    environment: &Environment,
    project: &Path,
    content: bool,
    id: &str,
    source: Option<&str>,
    stores: &[StoreSpec],
) -> Result<Value> {
    let discovery = discover_filtered(
        environment,
        project,
        content,
        stores,
        Some((id, source)),
        None,
    )?;
    let found: Vec<_> = discovery.sessions.iter().collect();
    if found.len() != 1 {
        anyhow::bail!(
            "expected one source/session match for {id}, found {}; use --source to disambiguate",
            found.len()
        );
    }
    Ok(found[0].row())
}

fn discover_filtered(
    environment: &Environment,
    project: &Path,
    content: bool,
    stores: &[StoreSpec],
    target: Option<(&str, Option<&str>)>,
    since: Option<&Path>,
) -> Result<Discovery> {
    let includes =
        |source: &str| target.is_none_or(|(_, wanted)| wanted.is_none_or(|s| s == source));
    let project = files::absolute(project)?;
    let normalized = files::norm(&project.to_string_lossy());
    let previous = Inventory::load(since, &normalized)?;
    let mut unchanged = Vec::new();
    let mut diagnostics = Vec::new();
    let ids = match if includes("dsh") {
        registry(environment, &normalized)
    } else {
        Ok(BTreeSet::new())
    } {
        Ok(ids) => ids,
        Err(e) => {
            diagnostics.push(json!({"source":"dsh-registry","reason":e.to_string()}));
            BTreeSet::new()
        }
    };
    let mut sessions = Vec::new();
    let mut inputs = Vec::<(String, PathBuf, Option<String>)>::new();
    let mut agy_titles = BTreeMap::<String, String>::new();
    for (source, root) in [
        ("claude-code", environment.home.join(".claude/projects")),
        ("codex", environment.home.join(".codex/sessions")),
    ] {
        if !includes(source) {
            continue;
        }
        let mut roots = vec![root];
        roots.extend(stores::paths(stores, source).into_iter().cloned());
        let mut files = Vec::new();
        for root in &roots {
            let candidates = if root.is_file() {
                vec![root.clone()]
            } else {
                existing_files(root, &mut diagnostics)
            };
            files.extend(candidates.into_iter().filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy();
                name.ends_with(".jsonl")
                    || (source == "codex"
                        && (name.ends_with(".jsonl.zst") || name.ends_with(".jsonl.zstd"))
                        && !path.with_extension("").exists())
            }));
        }
        files.sort();
        files.dedup();
        diagnostics.push(json!({
            "source":source,
            "available":roots.iter().any(|path| path.exists()),
            "candidate_files":files.len()
        }));
        for path in files {
            inputs.push((source.into(), path, None));
        }
    }
    let dsh = environment.home.join(".dsh/sessions");
    let mut dsh_roots = vec![dsh];
    dsh_roots.extend(stores::paths(stores, "dsh").into_iter().cloned());
    let mut versions = BTreeMap::<PathBuf, (u64, PathBuf)>::new();
    let version_re = Regex::new(r"^session\.v(\d+)\.jsonl\.zstd$")?;
    let mut dsh_files = Vec::new();
    if includes("dsh") {
        for root in &dsh_roots {
            if root.is_file() {
                dsh_files.push(root.clone());
            } else {
                dsh_files.extend(existing_files(root, &mut diagnostics));
            }
        }
    }
    for path in dsh_files {
        if let Some(caps) = path
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| version_re.captures(s))
        {
            let version = caps[1].parse::<u64>()?;
            let parent = path.parent().unwrap().to_path_buf();
            if versions.get(&parent).is_none_or(|(old, _)| version > *old) {
                versions.insert(parent, (version, path));
            }
        }
    }
    diagnostics.push(json!({
        "source":"dsh",
        "available":dsh_roots.iter().any(|path| path.exists()),
        "candidate_files":versions.len()
    }));
    for (_, (_, path)) in versions {
        inputs.push(("dsh".into(), path, None));
    }
    if includes("magent") {
        let mut roots = vec![environment.home.join(".magent/sessions")];
        roots.extend(stores::paths(stores, "magent").into_iter().cloned());
        let mut summaries = Vec::new();
        for root in &roots {
            if root.exists() {
                match files::walk(root, 4) {
                    Ok(paths) => summaries.extend(paths.into_iter().filter(|path| {
                        path.file_name().is_some_and(|name| name == "summary.json")
                    })),
                    Err(error) => diagnostics
                        .push(json!({"source":"magent","path":root,"reason":error.to_string()})),
                }
            }
        }
        summaries.sort();
        summaries.dedup();
        let mut candidates = 0;
        for summary_path in summaries {
            let bytes = match fs::read(&summary_path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    diagnostics.push(json!({
                        "source":"magent",
                        "path":summary_path,
                        "reason":error.to_string()
                    }));
                    continue;
                }
            };
            let summary: Value = match serde_json::from_slice(&bytes) {
                Ok(value) => value,
                Err(error) => {
                    diagnostics.push(json!({
                        "source":"magent",
                        "path":summary_path,
                        "reason":error.to_string()
                    }));
                    continue;
                }
            };
            let dir = summary_path.parent().unwrap();
            let history = dir.join("chat_history.jsonl");
            if !history.is_file() {
                continue;
            }
            let cwd = summary["info"]["cwd"]
                .as_str()
                .filter(|cwd| !cwd.is_empty());
            let git_root = summary["git_root_dir"]
                .as_str()
                .filter(|cwd| !cwd.is_empty());
            let matched = [cwd, git_root]
                .into_iter()
                .flatten()
                .find(|cwd| files::within(cwd, &normalized));
            if !content && matched.is_none() {
                continue;
            }
            let id = magent::session_id(&summary, dir);
            if target.is_some_and(|(wanted, _)| wanted != id.as_str()) {
                continue;
            }
            candidates += 1;
            inputs.push((
                "magent".into(),
                history,
                matched.or(cwd).or(git_root).map(String::from),
            ));
        }
        diagnostics.push(json!({
            "source":"magent",
            "available":roots.iter().any(|path| path.exists()),
            "candidate_files":candidates
        }));
    }
    if includes("agy") {
        let mut roots = vec![environment.home.join(".gemini/antigravity-cli")];
        roots.extend(
            stores::paths(stores, "agy")
                .into_iter()
                .map(|path| agy::store_root_path(path)),
        );
        roots.sort();
        roots.dedup();
        let mut candidates = 0;
        let mut available = false;
        for root in &roots {
            let brain = root.join("brain");
            if !brain.is_dir() {
                continue;
            }
            available = true;
            let metadata = match agy::metadata(root) {
                Ok(metadata) => metadata,
                Err(error) => {
                    diagnostics
                        .push(json!({"source":"agy","path":root,"reason":error.to_string()}));
                    BTreeMap::new()
                }
            };
            match fs::read_dir(&brain) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                            continue;
                        }
                        let id = entry.file_name().to_string_lossy().into_owned();
                        let Some(file) = agy::transcript(&entry.path()) else {
                            continue;
                        };
                        let Some(meta) = metadata.get(&id) else {
                            if content {
                                candidates += 1;
                                inputs.push(("agy".into(), file, None));
                            }
                            continue;
                        };
                        let matched = meta
                            .workspaces
                            .iter()
                            .find(|workspace| files::within(workspace, &normalized));
                        if !content && matched.is_none() {
                            continue;
                        }
                        if let Some(title) = &meta.title {
                            agy_titles.insert(id, title.clone());
                        }
                        candidates += 1;
                        inputs.push((
                            "agy".into(),
                            file,
                            matched.or_else(|| meta.workspaces.first()).cloned(),
                        ));
                    }
                }
                Err(error) => {
                    diagnostics.push(json!({
                        "source":"agy",
                        "path":brain,
                        "reason":error.to_string()
                    }));
                }
            }
        }
        diagnostics.push(json!({
            "source":"agy",
            "available":available,
            "candidate_files":candidates
        }));
    }
    let mut seen = BTreeSet::new();
    let mut copilot_stores = environment.vscode_stores();
    copilot_stores.extend(stores::paths(stores, "copilot").into_iter().cloned());
    for store in copilot_stores {
        if !includes("copilot") || !store.exists() || !seen.insert(store.clone()) {
            continue;
        }
        for file in existing_files(&store, &mut diagnostics)
            .into_iter()
            .filter(|p| p.file_name().is_some_and(|s| s == "workspace.json"))
        {
            let read_folder = || -> Result<String> {
                let value: Value = serde_json::from_slice(&fs::read(&file)?)?;
                let folder = value["folder"]
                    .as_str()
                    .context("workspace folder is missing")?;
                Ok(if let Some(uri) = folder.strip_prefix("file://") {
                    percent_decode_str(uri).decode_utf8()?.into_owned()
                } else {
                    folder.into()
                })
            };
            let folder = match read_folder() {
                Ok(folder) => folder,
                Err(e) => {
                    diagnostics
                        .push(json!({"source":"copilot","path":file,"reason":e.to_string()}));
                    continue;
                }
            };
            if !content && !files::within(&folder, &normalized) {
                continue;
            }
            for path in existing_files(
                &file.parent().unwrap().join("chatSessions"),
                &mut diagnostics,
            ) {
                if path.extension().is_some_and(|e| e == "jsonl") {
                    inputs.push(("copilot".into(), path, Some(folder.clone())));
                }
            }
        }
    }
    let mut seen_inputs = BTreeSet::new();
    inputs.retain(|(source, file, _)| {
        let path = files::absolute(file).unwrap_or_else(|_| file.clone());
        seen_inputs.insert((source.clone(), path))
    });
    for (source, file, folder) in inputs {
        if let Some(row) = previous.unchanged(&source, &file) {
            let owned = row["cwd"]
                .as_str()
                .is_some_and(|cwd| files::within(cwd, &normalized))
                || (source == "dsh" && row["id"].as_str().is_some_and(|id| registered(&ids, id)));
            if owned {
                unchanged.push(row);
                continue;
            }
        }
        match parse_file(
            &source,
            &file,
            &normalized,
            content,
            &ids,
            folder.as_deref(),
            target.map(|(id, _)| id),
        ) {
            Ok(Some(mut session)) => {
                if session.source == "agy" {
                    if let Some(title) = agy_titles.get(&session.id) {
                        session.title = Some(title.clone());
                    }
                }
                sessions.push(session);
            }
            Ok(None) => {}
            Err(error) => {
                diagnostics.push(json!({"source":source,"file":file,"reason":error.to_string()}))
            }
        }
    }
    let (extra_sessions, extra_diagnostics) =
        extra::discover(environment, &normalized, content, stores, target);
    sessions.extend(extra_sessions);
    diagnostics.extend(extra_diagnostics);
    sessions.sort_by_key(|s| s.started_at.unwrap_or(0));
    let mut identities: BTreeSet<_> = unchanged
        .iter()
        .filter_map(|row| {
            Some((
                row["source"].as_str()?.to_string(),
                row["id"].as_str()?.to_string(),
            ))
        })
        .collect();
    sessions.retain(|s|{
        if target.is_some() || identities.insert((s.source.clone(),s.id.clone())){true}else{
            diagnostics.push(json!({"source":s.source,"file":s.file,"reason":"duplicate source/session ID; retained first file"}));false
        }
    });
    let not_seen = previous.not_seen(
        sessions
            .iter()
            .map(|s| (s.source.as_str(), s.file.as_path()))
            .chain(unchanged.iter().filter_map(|row| {
                Some((row["source"].as_str()?, Path::new(row["file"].as_str()?)))
            })),
    );
    let found: BTreeSet<_> = sessions
        .iter()
        .filter(|s| s.source == "dsh")
        .map(|s| s.id.clone())
        .chain(
            unchanged
                .iter()
                .filter(|row| row["source"] == "dsh")
                .filter_map(|row| row["id"].as_str().map(String::from)),
        )
        .collect();
    let missing: Vec<_> = ids.iter().filter(|id| !registered(&found, id)).collect();
    let registry = json!({"dsh_expected":ids.len(),"dsh_found":found.len(),"missing":missing});
    Ok(Discovery {
        sessions,
        diagnostics,
        registry,
        project,
        unchanged,
        not_seen,
        incremental: since.is_some(),
        content_search: content,
    })
}
