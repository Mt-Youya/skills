use super::environment::{Environment, PRODUCTS};
use super::model::Session;
use super::stores::{self, StoreSpec};
use super::{cline, cursor, grok, hermes, pi};
use crate::storage::files;
use serde_json::Value;
use std::path::PathBuf;

pub(super) fn discover(
    environment: &Environment,
    project: &str,
    content: bool,
    stores: &[StoreSpec],
    target: Option<(&str, Option<&str>)>,
) -> (Vec<Session>, Vec<Value>) {
    let mut sessions = Vec::new();
    let mut diagnostics = Vec::new();
    let wanted =
        |source: &str| target.is_none_or(|(_, only)| only.is_none_or(|only| only == source));
    let id_filter = target.map(|(id, _)| id);
    let home = environment.home.as_path();

    if wanted("pi") {
        let roots = roots(home.join(".pi/agent/sessions"), stores::paths(stores, "pi"));
        sessions.extend(pi::discover(
            &roots,
            project,
            content,
            id_filter,
            &mut diagnostics,
        ));
    }
    if wanted("grok-build") {
        let roots = roots(
            home.join(".grok/sessions"),
            stores::paths(stores, "grok-build"),
        );
        sessions.extend(grok::discover(
            &roots,
            project,
            content,
            id_filter,
            &mut diagnostics,
        ));
    }
    if wanted("hermes") {
        let roots = roots(home.join(".hermes"), stores::paths(stores, "hermes"));
        sessions.extend(hermes::discover(
            &roots,
            project,
            content,
            id_filter,
            &mut diagnostics,
        ));
    }
    if wanted("cursor") {
        let mut roots = vec![home.join(".cursor/chats")];
        roots.extend(stores::paths(stores, "cursor").into_iter().cloned());
        sessions.extend(cursor::discover(
            &roots,
            project,
            content,
            id_filter,
            &mut diagnostics,
        ));
    }
    if wanted("cline") {
        let mut roots = vec![home.join(".cline/data")];
        for app in &environment.app_roots {
            for product in PRODUCTS {
                roots.push(
                    app.join(product)
                        .join("User/globalStorage/saoudrizwan.claude-dev"),
                );
            }
        }
        roots.extend(stores::paths(stores, "cline").into_iter().cloned());
        sessions.extend(cline::discover(
            &roots,
            project,
            content,
            id_filter,
            &mut diagnostics,
        ));
    }
    (sessions, diagnostics)
}

fn roots(default: PathBuf, extra: Vec<&PathBuf>) -> Vec<PathBuf> {
    let mut roots = vec![default];
    roots.extend(extra.into_iter().cloned());
    roots.sort();
    roots.dedup();
    roots
}

pub(super) fn accept(
    mut session: Session,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Option<Session> {
    if id_filter.is_some_and(|id| id != session.id) || session.messages.is_empty() {
        return None;
    }
    let cwd_matches = session.cwd.as_ref().map(|cwd| files::within(cwd, project));
    if cwd_matches == Some(true) {
        session.r#match = "cwd".into();
        return Some(session);
    }
    if !content || !mentions_project(&session, project) {
        return None;
    }
    session.r#match = "content".into();
    Some(session)
}

fn mentions_project(session: &Session, project: &str) -> bool {
    let project = project.to_lowercase();
    session.messages.iter().any(|message| {
        let text = message.text.to_lowercase();
        text.contains(&project)
            || text.contains(&project.replace('/', "\\"))
            || (cfg!(target_os = "macos")
                && project
                    .strip_prefix("/private/")
                    .is_some_and(|path| text.contains(&format!("/{path}"))))
    })
}
