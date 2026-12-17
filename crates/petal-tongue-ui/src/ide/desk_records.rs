// SPDX-License-Identifier: AGPL-3.0-or-later
//! Native lineage and ledger details shared by the two LAN windows.
use super::state::{Action, Buffer, State};
use egui::{Color32, RichText};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const LIMIT: u64 = 2 * 1024 * 1024;
const PAGE: usize = 8;
const GREEN: Color32 = Color32::from_rgb(108, 208, 176);

fn file_in(root: &Path, relative: &str) -> Option<PathBuf> {
    let base = root.canonicalize().ok()?;
    let file = base.join(relative).canonicalize().ok()?;
    (file.starts_with(base) && file.is_file()).then_some(file)
}
fn read_small(root: &Path, relative: &str) -> Option<String> {
    let mut f = fs::File::open(file_in(root, relative)?)
        .ok()?
        .take(LIMIT + 1);
    let mut content = String::new();
    f.read_to_string(&mut content).ok()?;
    (content.len() <= LIMIT as usize).then_some(content)
}
fn clean(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 96
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}
fn lineage(root: &Path, id: u32) -> Option<(String, String)> {
    let source = read_small(root, "gardens/projectFOUNDATION/lineage/THREAD_INDEX.toml")?;
    let data: toml::Value = toml::from_str(&source).ok()?;
    let t = data
        .get("threads")?
        .as_array()?
        .iter()
        .find(|t| t.get("id").and_then(toml::Value::as_integer) == Some(i64::from(id)))?;
    let get = |key: &str| t.get(key).and_then(toml::Value::as_str);
    let title = get("name")?;
    let draft = format!(
        "# {title}\n\nFOUNDATION thread {id}\n\nExpression: {}\nTargets: {}\n\n## Observations\n\n",
        get("expression")?,
        get("data_targets")?
    );
    Some((title.into(), draft))
}
fn note(state: &mut State, id: u32, draft: String) -> Vec<Action> {
    let path = format!(
        "{}/lower-willis-notes/thread-{id:02}.md",
        state
            .workspace
            .trim_end_matches(['\\', '/'])
            .replace('\\', "/")
    );
    state.board.clear();
    if let Some(n) = state
        .buffers
        .iter()
        .position(|b| b.path.replace('\\', "/") == path)
    {
        state.current = Some(n);
        state.die_step = n + 1;
        return vec![];
    }
    // A failed existence check must go to the server, never to a fresh draft.
    if !matches!(Path::new(&path).try_exists(), Ok(false)) {
        return state.want_file(&path);
    }
    // The server compares if_mtime on existing files. A file created while
    // this draft is open must trigger the normal conflict workflow.
    state.buffers.push(Buffer {
        path,
        text: draft,
        saved: String::new(),
        mtime: Some(0),
        notice: None,
        changed_on_disk: false,
    });
    state.current = Some(state.buffers.len() - 1);
    state.die_step = state.buffers.len();
    vec![]
}

pub(super) fn working_note(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    let Some(id) = state
        .board
        .strip_prefix("thread ")
        .and_then(|s| s.parse::<u32>().ok())
    else {
        return;
    };
    let key = ui.id().with(("foundation-index", &state.workspace, id));
    let item = ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_insert_with(key, || lineage(Path::new(&state.workspace), id))
            .clone()
    });
    if let Some((title, content)) = item {
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Working note")
                .on_hover_text("Open local Markdown. New notes remain unsaved until Ctrl+S.")
                .clicked()
            {
                actions.extend(note(state, id, content));
            }
            ui.small(title);
        });
    } else {
        ui.weak("FOUNDATION index unavailable in this workspace.");
    }
}

#[derive(Debug)]
struct Row {
    lab: String,
    kind: String,
    ts: i64,
    ok: Option<bool>,
    metric: Option<(&'static str, f64)>,
}
fn row(line: &[u8]) -> Option<Row> {
    let v: Value = serde_json::from_slice(line).ok()?;
    let lab = v["lab"].as_str().filter(|s| clean(s))?;
    let kind = v["kind"].as_str().filter(|s| clean(s)).unwrap_or("other");
    let result = &v["result"];
    let metric = [
        "mean_ratio",
        "fitness",
        "score",
        "ks_top",
        "snr_consistent",
        "log2fc",
        "files",
        "packages",
        "chapters",
        "pages",
        "value",
    ]
    .into_iter()
    .find_map(|k| Some((k, result[k].as_f64()?)));
    Some(Row {
        lab: lab.into(),
        kind: kind.into(),
        ts: v["ts"].as_i64()?,
        ok: result["ok"].as_bool(),
        metric,
    })
}
#[derive(Default)]
struct Snapshot {
    rows: Vec<Row>,
    labs: BTreeSet<String>,
    listed: Option<usize>,
    partial: bool,
    skipped: usize,
    available: bool,
}
fn scan(root: &Path) -> Snapshot {
    let mut s = Snapshot::default();
    if let Some(c) = read_small(root, "data/gut/live-labs.json")
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        && let Some(a) = c["labs"].as_array()
    {
        s.labs.extend(
            a.iter()
                .filter_map(|v| v["id"].as_str())
                .filter(|v| clean(v))
                .map(str::to_string),
        );
        s.listed = Some(s.labs.len());
    }
    let Some(mut f) =
        file_in(root, "data/gut/experiment-runs.jsonl").and_then(|p| fs::File::open(p).ok())
    else {
        return s;
    };
    let Ok(meta) = f.metadata() else { return s };
    let start = meta.len().saturating_sub(LIMIT);
    s.partial = start != 0;
    if f.seek(SeekFrom::Start(start.saturating_sub(1))).is_err() {
        return s;
    }
    let mut bytes = vec![];
    if f.take(LIMIT + 1).read_to_end(&mut bytes).is_err() {
        return s;
    }
    s.available = true;
    let mut lines = bytes.split(|b| *b == b'\n');
    if s.partial {
        lines.next();
    }
    for line in lines.filter(|l| !l.is_empty()) {
        if let Some(r) = row(line) {
            s.labs.insert(r.lab.clone());
            s.rows.push(r);
        } else {
            s.skipped += 1;
        }
    }
    s.rows.reverse();
    s
}
#[derive(Clone, Default)]
struct Panel {
    snapshot: Arc<Snapshot>,
    pending: Option<Arc<Mutex<Option<Snapshot>>>>,
    last: Option<Instant>,
    filter: String,
    page: usize,
}
fn stamp(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0).map_or_else(
        || "Unknown time".into(),
        |v| v.format("%Y-%m-%d %H:%M UTC").to_string(),
    )
}
fn chart(ui: &mut egui::Ui, rows: &[&Row]) {
    let Some((metric, _)) = rows.iter().find_map(|r| r.metric) else {
        return;
    };
    let mut values: Vec<_> = rows
        .iter()
        .filter_map(|r| r.metric)
        .filter(|(m, _)| *m == metric)
        .map(|(_, v)| v)
        .take(120)
        .collect();
    values.reverse();
    let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    ui.small(format!(
        "{metric}   ·   {} readings in file order   ·   {lo:.5} to {hi:.5}",
        values.len()
    ));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 72.), egui::Sense::hover());
    let paint = ui.painter_at(rect);
    paint.rect_filled(rect, 4., Color32::from_rgb(15, 32, 44));
    let mut prev = None;
    for (i, &v) in values.iter().enumerate() {
        let x = if values.len() == 1 {
            0.5
        } else {
            i as f32 / (values.len() - 1) as f32
        };
        let y = if hi == lo {
            0.5
        } else {
            ((hi - v) / (hi - lo)) as f32
        };
        let point = egui::pos2(
            rect.left() + 6. + x * (rect.width() - 12.),
            rect.top() + 6. + y * 60.,
        );
        if let Some(p) = prev {
            paint.line_segment([p, point], egui::Stroke::new(1.4_f32, GREEN));
        }
        paint.circle_filled(point, 2., GREEN);
        prev = Some(point);
    }
}
/// Only the disk-backed pages poll, using a bounded worker per open workspace.
pub(super) fn ledger(ui: &mut egui::Ui, workspace: &str) {
    let id = egui::Id::new(("nest-ledger", workspace));
    let mut panel = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Panel>(id).unwrap_or_default());
    if let Some(data) = panel.pending.as_ref().and_then(|p| p.lock().ok()?.take()) {
        panel.snapshot = Arc::new(data);
        panel.pending = None;
        panel.last = Some(Instant::now());
    }
    ui.horizontal_wrapped(|ui| {
        ui.strong("Local experiment ledger");
        if ui.button("Refresh").clicked() {
            panel.last = None;
        }
        if panel.pending.is_some() {
            ui.spinner();
        }
    });
    if panel.pending.is_none()
        && panel
            .last
            .is_none_or(|v| v.elapsed() >= Duration::from_secs(10))
    {
        let next = Arc::new(Mutex::new(None));
        panel.pending = Some(next.clone());
        let ctx = ui.ctx().clone();
        let dir = PathBuf::from(workspace);
        std::thread::spawn(move || {
            let snapshot = scan(&dir);
            if let Ok(mut slot) = next.lock() {
                *slot = Some(snapshot);
            }
            ctx.request_repaint();
        });
    }
    ui.ctx().request_repaint_after(Duration::from_secs(2));
    let s = &panel.snapshot;
    if panel.last.is_some() || s.available {
        let scope = if s.partial {
            "latest 2 MiB"
        } else {
            "whole file"
        };
        ui.small(format!(
            "{} catalogued labs · {} run rows · {scope} · {} skipped",
            s.listed.map_or_else(|| "Unknown".into(), |n| n.to_string()),
            s.rows.len(),
            s.skipped
        ));
        if !s.available {
            ui.weak("Local ledger unavailable. No historical substitution.");
        }
        if let Some(last) = s.rows.first() {
            ui.label(format!("Last appended   {}", stamp(last.ts)));
        }
        let before = panel.filter.clone();
        egui::ComboBox::from_id_salt("ledger-lab")
            .selected_text(if before.is_empty() {
                "All labs"
            } else {
                &before
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut panel.filter, String::new(), "All labs");
                for name in &s.labs {
                    ui.selectable_value(&mut panel.filter, name.clone(), name);
                }
            });
        if panel.filter != before {
            panel.page = 0;
        }
        let rows: Vec<_> = s
            .rows
            .iter()
            .filter(|r| panel.filter.is_empty() || r.lab == panel.filter)
            .collect();
        if !panel.filter.is_empty() {
            chart(ui, &rows);
        }
        let pages = rows.len().div_ceil(PAGE).max(1);
        panel.page = panel.page.min(pages - 1);
        if rows.is_empty() {
            ui.weak("No matching rows in this window.");
        }
        for r in rows.iter().skip(panel.page * PAGE).take(PAGE) {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&r.lab).color(GREEN));
                ui.small(format!("{} · {}", r.kind, stamp(r.ts)));
                if let Some((key, v)) = r.metric {
                    ui.monospace(format!("{key} {v:.6}"));
                }
                if let Some(ok) = r.ok {
                    ui.label(if ok {
                        "reported OK"
                    } else {
                        "reported failure"
                    });
                }
            });
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(panel.page > 0, egui::Button::new("Newer"))
                .clicked()
            {
                panel.page -= 1;
            }
            ui.small(format!(
                "{} matches · page {} of {pages}",
                rows.len(),
                panel.page + 1
            ));
            if ui
                .add_enabled(panel.page + 1 < pages, egui::Button::new("Older"))
                .clicked()
            {
                panel.page += 1;
            }
        });
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, panel));
}

/// Optional read-only workspace view. No simulated server, editor or tool calls.
pub(super) fn offline_records(ui: &mut egui::Ui, workspace: &str) {
    if workspace.is_empty() {
        return;
    }
    ui.add_space(16.);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.strong("Local files · read only");
        ui.small("Reconnect to open notes, save or use the agent.");
        ui.collapsing("FOUNDATION lineage", |ui| {
            let key = ui.id().with(("offline-lineage", workspace));
            let list = ui.ctx().data_mut(|data| {
                data.get_temp_mut_or_insert_with(key, || {
                    threads_of(Path::new(workspace))
                        .into_iter()
                        .map(|t| format!("{:02}   {}   ·   {}", t.id, t.name, t.status))
                        .collect::<Vec<_>>()
                }).clone()
            });
            if list.is_empty() {
                ui.weak("No index in this workspace.");
            }
            for line in list {
                ui.label(line);
            }
        });
        ui.collapsing("Experiment ledger", |ui| ledger(ui, workspace));
    });
}

struct ThreadFace {
    id: u32,
    name: String,
    status: String,
    springs: String,
    expression: String,
    targets: String,
}

fn threads_of(root: &Path) -> Vec<ThreadFace> {
    let Some(source) = read_small(root, "gardens/projectFOUNDATION/lineage/THREAD_INDEX.toml")
    else {
        return Vec::new();
    };
    let Ok(data) = toml::from_str::<toml::Value>(&source) else {
        return Vec::new();
    };
    let Some(list) = data.get("threads").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|t| {
            let id = u32::try_from(t.get("id")?.as_integer()?).ok()?;
            let name = t.get("name")?.as_str()?.to_string();
            let status = t
                .get("status")
                .and_then(toml::Value::as_str)
                .unwrap_or("active")
                .to_string();
            let springs = t
                .get("springs")
                .and_then(toml::Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(toml::Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let expression = t.get("expression")?.as_str()?.to_string();
            let targets = t.get("data_targets")?.as_str()?.to_string();
            Some(ThreadFace {
                id,
                name,
                status,
                springs,
                expression,
                targets,
            })
        })
        .collect()
}

fn foundation_file(workspace: &str, relative: &str) -> String {
    format!(
        "{}/gardens/projectFOUNDATION/{relative}",
        workspace.trim_end_matches(['\\', '/']).replace('\\', "/")
    )
}

fn target_report(root: &Path, relative: &str) -> String {
    let path = format!("gardens/projectFOUNDATION/{relative}");
    let Some(text) = read_small(root, &path) else {
        return format!("targets not on this desk · {relative}");
    };
    let Ok(data) = toml::from_str::<toml::Value>(&text) else {
        return "targets file is not readable".into();
    };
    let Some(list) = data.get("targets").and_then(toml::Value::as_array) else {
        return "no targets listed".into();
    };
    let marked = list
        .iter()
        .filter(|t| t.get("validated").and_then(toml::Value::as_bool) == Some(true))
        .count();
    format!("{marked} / {} marked · {relative}", list.len())
}

/// The ten threads, read from the workspace. Open puts a file in the editor.
/// Run counts the targets marked in that thread's file. Nothing is fetched.
pub fn foundation_page(
    ui: &mut egui::Ui,
    state: &mut State,
    actions: &mut Vec<Action>,
    search: &mut String,
) -> bool {
    ui.strong("FOUNDATION · live on this desk");
    ui.small("Read from gardens/projectFOUNDATION. Open a file, or run the target count.");
    ui.add(
        egui::TextEdit::singleline(search)
            .desired_width(350.)
            .hint_text("Find a thread or spring"),
    );
    ui.add_space(8.);
    let found = threads_of(Path::new(&state.workspace));
    if found.is_empty() {
        ui.weak("THREAD_INDEX.toml is not in this workspace.");
        return false;
    }
    let mut opened = false;
    let needle = search.to_lowercase();
    for thread in found {
        let blob = format!(
            "{} {} {} {}",
            thread.name, thread.springs, thread.status, thread.expression
        );
        if !needle.is_empty() && !blob.to_lowercase().contains(&needle) {
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(GREEN, format!("{:02}", thread.id));
            ui.strong(&thread.name);
            ui.small(format!("{} · {}", thread.status, thread.springs));
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Working note").clicked()
                && let Some((_, draft)) = lineage(Path::new(&state.workspace), thread.id)
            {
                actions.extend(note(state, thread.id, draft));
                opened = true;
            }
            if ui.button("Open expression").clicked() {
                actions.extend(state.want_file(&foundation_file(
                    &state.workspace,
                    &thread.expression,
                )));
                opened = true;
            }
            if ui.button("Open targets").clicked() {
                actions.extend(state.want_file(&foundation_file(
                    &state.workspace,
                    &thread.targets,
                )));
                opened = true;
            }
            if ui.button("Count targets").clicked() {
                let report = target_report(Path::new(&state.workspace), &thread.targets);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(egui::Id::new(("foundation-run", thread.id)), report);
                });
            }
            if let Some(report) = ui
                .ctx()
                .data(|d| d.get_temp::<String>(egui::Id::new(("foundation-run", thread.id))))
            {
                ui.small(report);
            }
        });
        ui.separator();
    }
    opened
}

fn lab_probe(root: &Path, lab: &str) -> (String, Option<String>) {
    let Some(text) = read_small(root, "data/gut/live-labs.json") else {
        return ("live-labs.json is not on this desk".into(), None);
    };
    let Ok(body) = serde_json::from_str::<Value>(&text) else {
        return ("live-labs.json is not readable".into(), None);
    };
    let Some(item) = body["labs"]
        .as_array()
        .and_then(|labs| labs.iter().find(|v| v["id"].as_str() == Some(lab)))
    else {
        return (format!("{lab} is not in the live catalog"), None);
    };
    let title = item["title"].as_str().unwrap_or(lab);
    let engine = item["engine"].as_str().unwrap_or("");
    let open = if engine.is_empty() {
        None
    } else {
        ["README.md", "Cargo.toml", "src/lib.rs"]
            .iter()
            .map(|name| format!("{engine}/{name}"))
            .find(|rel| file_in(root, rel).is_some())
            .or_else(|| file_in(root, engine).map(|_| engine.to_string()))
    };
    let where_ = if engine.is_empty() {
        "no local engine named".to_string()
    } else if open.is_some() || root.join(engine).is_dir() {
        format!("engine on disk · {engine}")
    } else {
        format!("engine not on disk · {engine}")
    };
    (format!("{title} · {where_}"), open)
}

fn remember_run(lab: &str, report: &str) {
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let dir = PathBuf::from(base).join("LowerWillis");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("local-runs.jsonl");
    let line = format!(
        "{{\"lab\":{lab:?},\"report\":{report:?},\"ts\":{}}}\n",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        use std::io::Write;
        let _ = file.write_all(line.as_bytes());
    }
}

/// The live catalog and the ledger. Run records a local probe and does not
/// append to the gut ledger. Open puts the engine file in the editor.
pub fn experiments_page(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) -> bool {
    ui.strong("EXPERIMENTS · live on this desk");
    ui.small("Catalog from data/gut/live-labs.json. Runs from the local ledger.");
    ledger(ui, &state.workspace);
    let id = egui::Id::new(("nest-ledger", &state.workspace));
    let chosen = ui.ctx().data(|d| {
        d.get_temp::<Panel>(id)
            .map(|p| p.filter)
            .unwrap_or_default()
    });
    ui.add_space(8.);
    let mut opened = false;
    ui.horizontal_wrapped(|ui| {
        if chosen.is_empty() {
            ui.weak("Choose a lab to check its local engine.");
        } else {
            if ui.button("Check engine").clicked() {
                let (report, _) = lab_probe(Path::new(&state.workspace), &chosen);
                remember_run(&chosen, &report);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(egui::Id::new(("lab-run", &state.workspace)), report);
                });
            }
            if ui.button("Open engine").clicked() {
                let (report, rel) = lab_probe(Path::new(&state.workspace), &chosen);
                if let Some(rel) = rel {
                    let path = format!(
                        "{}/{rel}",
                        state.workspace.trim_end_matches(['\\', '/']).replace('\\', "/")
                    );
                    actions.extend(state.want_file(&path));
                    opened = true;
                } else {
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(egui::Id::new(("lab-run", &state.workspace)), report);
                    });
                }
            }
        }
        if let Some(report) = ui.ctx().data(|d| {
            d.get_temp::<String>(egui::Id::new(("lab-run", &state.workspace)))
        }) {
            ui.small(report);
        }
    });
    opened
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_note_is_unsaved_and_reopening_keeps_changes() {
        let mut s = State::new(Some("not-a-real-folder".into()), None);
        assert!(note(&mut s, 7, "draft".into()).is_empty());
        assert!(s.buffers[0].dirty());
        assert_eq!(s.buffers[0].mtime, Some(0));
        s.buffers[0].text.push('!');
        note(&mut s, 7, "replacement".into());
        assert_eq!(s.buffers.len(), 1);
        assert_eq!(s.buffer().unwrap().text, "draft!");
        assert!(matches!(s.save_current().as_slice(), [Action::Save(0)]));
    }
    #[test]
    fn a_thread_on_disk_can_be_counted_and_a_lab_can_be_probed() {
        let root = std::env::temp_dir().join(format!("lw-found-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let base = root.join("gardens/projectFOUNDATION");
        fs::create_dir_all(base.join("lineage")).unwrap();
        fs::create_dir_all(base.join("data/targets")).unwrap();
        fs::write(
            base.join("lineage/THREAD_INDEX.toml"),
            "[[threads]]\nid = 1\nname = \"Tide\"\nstatus = \"active\"\nsprings = [\"hotSpring\"]\nexpression = \"expressions/tide.md\"\ndata_targets = \"data/targets/tide.toml\"\n",
        )
        .unwrap();
        fs::write(
            base.join("data/targets/tide.toml"),
            "[[targets]]\nid = \"a\"\nvalidated = true\n[[targets]]\nid = \"b\"\nvalidated = false\n",
        )
        .unwrap();
        let found = threads_of(&root);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Tide");
        assert_eq!(
            target_report(&root, "data/targets/tide.toml"),
            "1 / 2 marked · data/targets/tide.toml"
        );
        fs::create_dir_all(root.join("data/gut")).unwrap();
        fs::create_dir_all(root.join("protoKarya/LiTHIUM")).unwrap();
        fs::write(root.join("protoKarya/LiTHIUM/README.md"), "lab").unwrap();
        fs::write(
            root.join("data/gut/live-labs.json"),
            "{\"labs\":[{\"id\":\"lithium-suite\",\"title\":\"LiTHIUM\",\"engine\":\"protoKarya/LiTHIUM\"}]}",
        )
        .unwrap();
        let (report, open) = lab_probe(&root, "lithium-suite");
        assert!(report.contains("engine on disk"), "{report}");
        assert_eq!(open.as_deref(), Some("protoKarya/LiTHIUM/README.md"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rows_keep_numeric_values_and_skip_partial_records() {
        let r = row(
            br#"{"lab":"a-test","ts":10,"result":{"ok":false,"score":0.75,"line":"private text"}}"#,
        )
        .unwrap();
        assert_eq!(r.metric, Some(("score", 0.75)));
        assert_eq!(r.ok, Some(false));
        assert!(!format!("{r:?}").contains("private text"));
        assert!(row(b"{").is_none());
    }
    #[test]
    fn bounded_tail_and_append() {
        let root = std::env::temp_dir().join(format!("lw-ledger-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        assert!(!scan(&root).available);
        fs::create_dir_all(root.join("data/gut")).unwrap();
        let path = root.join("data/gut/experiment-runs.jsonl");
        let content = format!(
            "{}\n{{\"ts\":123,\"lab\":\"first\"}}\n{{",
            "x".repeat(LIMIT as usize)
        );
        fs::write(&path, &content).unwrap();
        let a = scan(&root);
        assert!(a.partial && a.rows.len() == 1 && a.skipped == 1);
        fs::write(&path, content + "\"ts\":124,\"lab\":\"last\"}\n").unwrap();
        assert_eq!(scan(&root).rows[0].lab, "last");
        fs::remove_file(path).unwrap();
        for dir in [root.join("data/gut"), root.join("data"), root] {
            fs::remove_dir(dir).unwrap();
        }
    }
}
