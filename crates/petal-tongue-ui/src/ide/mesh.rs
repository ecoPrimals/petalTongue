// SPDX-License-Identifier: AGPL-3.0-or-later
//! The three faces, read from this desk.
//!
//! Lower is the window and the nucleus seated here. Middle is the experiment
//! ledger and the live labs. Upper is the footprint tree and the gates the
//! mesh already wrote down. Nothing is fetched from the WAN to draw this.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::Value;

/// One face of the local mirror.
pub fn page(workspace: &Path, face: &str, nucleus: &[(&str, &str, bool)]) -> String {
    let mut out = String::new();
    match face {
        "lower" => lower(&mut out, workspace, nucleus),
        "middle" => middle(&mut out, workspace),
        "upper" => upper(&mut out, workspace),
        "hud" => hud(&mut out, workspace),
        "cross" => cross(&mut out, workspace),
        other if is_zone(other) => zone(&mut out, workspace, other, nucleus),
        _ => {
            out.push_str(
                "lower · this desk\nmiddle · experiments\nupper · footprint\nhud · the body\ncross · the two IDEs\n",
            );
        }
    }
    out
}

/// A face of the HUD body, seated in this window.
pub fn is_zone(face: &str) -> bool {
    ZONES.iter().any(|zone| zone.id == face)
}

/// The body button, then each zone, for the row under the pages.
pub fn zone_buttons() -> &'static [(&'static str, &'static str)] {
    &[
        ("hud", "body"),
        ("head", "head"),
        ("brain", "brain"),
        ("heart", "heart"),
        ("torso", "torso"),
        ("gut", "gut"),
        ("arms", "arms"),
        ("legs", "legs"),
        ("feet", "feet"),
    ]
}

fn lower(out: &mut String, workspace: &Path, nucleus: &[(&str, &str, bool)]) {
    out.push_str("LOWER · this desk\n");
    out.push_str("The editor, the chat, and the pasted images live here.\n");
    if nucleus.is_empty() {
        out.push_str("The nucleus has not reported yet.\n");
    } else {
        for (layer, primal, here) in nucleus {
            let mark = if *here { "here" } else { "absent" };
            out.push_str(&format!("{layer} · {primal} · {mark}\n"));
        }
    }
    let pastes = workspace.join("pastes");
    let n = std::fs::read_dir(&pastes)
        .map(|dir| dir.filter_map(Result::ok).count())
        .unwrap_or(0);
    out.push_str(&format!("pastes · {n} files in pastes/\n"));
    out.push_str("Squirrel on this desk carries the chat and the file looks.\n");
}

struct Tag {
    id: &'static str,
    say: &'static str,
}

struct Zone {
    id: &'static str,
    label: &'static str,
    tags: &'static [Tag],
}

/// The HUD body, names and roles only. No addresses, no coordinates.
const ZONES: &[Zone] = &[
    Zone {
        id: "head",
        label: "HEAD · FOREHEAD",
        tags: &[
            Tag { id: "university", say: "GaiaU" },
            Tag { id: "spore", say: "crown · coGen" },
            Tag { id: "thesis", say: "UPPER thesis" },
            Tag { id: "lab", say: "science ethics" },
            Tag { id: "membrane", say: "at-home membrane" },
        ],
    },
    Zone {
        id: "brain",
        label: "BRAIN · DESK",
        tags: &[
            Tag { id: "desk", say: "litho desk" },
            Tag { id: "echo", say: "as above · so below" },
            Tag { id: "med", say: "neural APU" },
            Tag { id: "dev", say: "this window" },
        ],
    },
    Zone {
        id: "heart",
        label: "HEART · CHAMBERS",
        tags: &[
            Tag { id: "mesh", say: "mesh catch" },
            Tag { id: "primals", say: "nucleus" },
        ],
    },
    Zone {
        id: "torso",
        label: "TORSO · BODY",
        tags: &[
            Tag { id: "nest", say: "nestgate body" },
            Tag { id: "corona", say: "live corona" },
            Tag { id: "atlas", say: "body on earth" },
        ],
    },
    Zone {
        id: "gut",
        label: "GUT · bingoCube",
        tags: &[
            Tag { id: "bingo", say: "gut engine" },
            Tag { id: "water", say: "right tract" },
            Tag { id: "reedit", say: "left bolus" },
        ],
    },
    Zone {
        id: "arms",
        label: "ARMS · REACH",
        tags: &[
            Tag { id: "detroit", say: "wide body L" },
            Tag { id: "tuebor", say: "defend R" },
            Tag { id: "library", say: "Alexandria" },
        ],
    },
    Zone {
        id: "legs",
        label: "LEGS · PATH",
        tags: &[
            Tag { id: "earth", say: "EARTH goggles" },
            Tag { id: "fp", say: "FootPrint" },
            Tag { id: "walk", say: "surface walk" },
        ],
    },
    Zone {
        id: "feet",
        label: "FEET · GROUND",
        tags: &[
            Tag { id: "365", say: "art skin" },
            Tag { id: "kevin", say: "ME face" },
            Tag { id: "ground", say: "left foot · map" },
        ],
    },
];

fn hud(out: &mut String, workspace: &Path) {
    let mesh = mesh_voice(workspace);
    out.push_str("HUD · mesh WAN IDE, heard from this LAN mirror\n");
    out.push_str("Nine rings, far to near: geosync, skin, head, brain, heart, guts, metabolism, muscle, ground.\n");
    out.push_str("Geosync is the far view. Ground is the near ring. The zones below are the seats.\n");
    for zone in ZONES {
        let label = mesh
            .iter()
            .find(|heard| heard.id == zone.id)
            .map(|heard| heard.label.as_str())
            .filter(|label| !label.is_empty())
            .unwrap_or(zone.label);
        out.push_str(&format!("\n{label}\n"));
        for tag in zone.tags {
            let say = mesh_say(&mesh, zone.id, tag.id).unwrap_or(tag.say);
            out.push_str(&format!("  {} · {say}\n", tag.id));
        }
    }
}

fn zone(out: &mut String, workspace: &Path, face: &str, nucleus: &[(&str, &str, bool)]) {
    let mesh = mesh_voice(workspace);
    let Some(zone) = ZONES.iter().find(|zone| zone.id == face) else {
        hud(out, workspace);
        return;
    };
    let label = mesh
        .iter()
        .find(|heard| heard.id == zone.id)
        .map(|heard| heard.label.as_str())
        .filter(|label| !label.is_empty())
        .unwrap_or(zone.label);
    out.push_str(&format!("{label}\n"));
    for tag in zone.tags {
        let say = mesh_say(&mesh, zone.id, tag.id).unwrap_or(tag.say);
        out.push_str(&format!("  {} · {say}\n", tag.id));
    }
    out.push('\n');
    match face {
        "heart" => {
            if nucleus.is_empty() {
                out.push_str("The nucleus has not reported yet.\n");
            } else {
                for (layer, primal, here) in nucleus {
                    let mark = if *here { "here" } else { "absent" };
                    out.push_str(&format!("{layer} · {primal} · {mark}\n"));
                }
            }
        }
        "gut" => middle(out, workspace),
        "legs" => upper(out, workspace),
        "brain" => out.push_str("This window is the desk. The chat and the editor are the brain seat.\n"),
        _ => {}
    }
}

struct Heard {
    id: String,
    label: String,
    y: Option<f32>,
    color: Option<[u8; 3]>,
    tags: Vec<(String, String)>,
}

/// One seat of the body, ready to draw. `say` never carries an address.
pub struct Organ {
    pub id: &'static str,
    pub label: String,
    pub y: f32,
    pub rgb: [u8; 3],
    pub tags: Vec<(String, String)>,
}

/// The eight zones, mesh wording where the petal on this desk has it.
pub fn organs(workspace: &Path) -> Vec<Organ> {
    let mesh = mesh_voice(workspace);
    ZONES
        .iter()
        .map(|zone| {
            let heard = mesh.iter().find(|heard| heard.id == zone.id);
            let label = heard
                .map(|heard| heard.label.as_str())
                .filter(|label| !label.is_empty())
                .unwrap_or(zone.label)
                .to_string();
            let y = heard.and_then(|heard| heard.y).unwrap_or(fallback_y(zone.id));
            let rgb = heard
                .and_then(|heard| heard.color)
                .unwrap_or(fallback_rgb(zone.id));
            let tags = match heard {
                Some(heard) if !heard.tags.is_empty() => {
                    let mut tags: Vec<(String, String)> = zone
                        .tags
                        .iter()
                        .map(|tag| {
                            let say = heard
                                .tags
                                .iter()
                                .find(|(id, _)| id == tag.id)
                                .map(|(_, say)| say.clone())
                                .unwrap_or_else(|| tag.say.to_string());
                            (tag.id.to_string(), say)
                        })
                        .collect();
                    for (id, say) in &heard.tags {
                        if zone.tags.iter().any(|tag| tag.id == id) {
                            continue;
                        }
                        tags.push((id.clone(), say.clone()));
                    }
                    tags
                }
                _ => zone
                    .tags
                    .iter()
                    .map(|tag| (tag.id.to_string(), tag.say.to_string()))
                    .collect(),
            };
            Organ {
                id: zone.id,
                label,
                y,
                rgb,
                tags,
            }
        })
        .collect()
}

fn fallback_y(id: &str) -> f32 {
    match id {
        "head" => 13.0,
        "brain" => 22.0,
        "heart" => 34.0,
        "arms" => 40.0,
        "torso" => 46.0,
        "gut" => 58.0,
        "legs" => 74.0,
        "feet" => 90.0,
        _ => 50.0,
    }
}

fn fallback_rgb(id: &str) -> [u8; 3] {
    match id {
        "head" => [255, 140, 107],
        "brain" => [155, 126, 212],
        "heart" => [224, 86, 253],
        "torso" => [253, 224, 71],
        "gut" => [255, 217, 61],
        "arms" => [107, 203, 119],
        "legs" => [77, 150, 255],
        "feet" => [88, 166, 255],
        _ => [180, 190, 200],
    }
}

/// The mesh petal on this desk. Addresses in that file stay unread.
fn mesh_voice(workspace: &Path) -> Vec<Heard> {
    let path = workspace.join("static/rustscript/src/petals/hud-vitruvian-live.ts");
    std::fs::read_to_string(path)
        .map(|text| hear_zones(&text))
        .unwrap_or_default()
}

fn mesh_say<'a>(mesh: &'a [Heard], zone: &str, tag: &str) -> Option<&'a str> {
    mesh.iter()
        .find(|heard| heard.id == zone)
        .and_then(|heard| heard.tags.iter().find(|(id, _)| id == tag))
        .map(|(_, say)| say.as_str())
}

fn hear_zones(source: &str) -> Vec<Heard> {
    let Some(at) = source.find("const ZONES") else {
        return Vec::new();
    };
    let rest = &source[at..];
    let end = rest.find("\n];").unwrap_or(rest.len());
    let mut zones = Vec::new();
    let mut current: Option<Heard> = None;
    let mut in_tags = false;
    for line in rest[..end].lines() {
        let trim = line.trim();
        if trim.starts_with("tags:") {
            in_tags = true;
            continue;
        }
        if in_tags {
            if trim.starts_with(']') {
                in_tags = false;
                continue;
            }
            if let (Some(id), Some(say)) = (quoted_after(line, "id"), quoted_after(line, "say")) {
                if let Some(zone) = current.as_mut() {
                    zone.tags.push((id, say));
                }
            }
            continue;
        }
        if let Some(id) = quoted_after(line, "id") {
            if let Some(done) = current.take() {
                zones.push(done);
            }
            current = Some(Heard {
                id,
                label: String::new(),
                y: None,
                color: None,
                tags: Vec::new(),
            });
            continue;
        }
        if let Some(label) = quoted_after(line, "label") {
            if let Some(zone) = current.as_mut() {
                zone.label = label;
            }
        }
        if let Some(y) = number_after(line, "y") {
            if let Some(zone) = current.as_mut() {
                zone.y = Some(y);
            }
        }
        if let Some(color) = quoted_after(line, "color").and_then(|hex| rgb(&hex)) {
            if let Some(zone) = current.as_mut() {
                zone.color = Some(color);
            }
        }
    }
    if let Some(done) = current {
        zones.push(done);
    }
    zones
}

fn number_after(line: &str, key: &str) -> Option<f32> {
    let marker = format!("{key}:");
    let rest = line.get(line.find(&marker)? + marker.len()..)?.trim();
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if num.is_empty() { None } else { num.parse().ok() }
}

fn rgb(hex: &str) -> Option<[u8; 3]> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    Some([
        u8::from_str_radix(&h[0..2], 16).ok()?,
        u8::from_str_radix(&h[2..4], 16).ok()?,
        u8::from_str_radix(&h[4..6], 16).ok()?,
    ])
}

/// A quoted value after `key:`. A value that carries an address is dropped.
fn quoted_after(line: &str, key: &str) -> Option<String> {
    let marker = format!("{key}:");
    let rest = line.get(line.find(&marker)? + marker.len()..)?;
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i] != b'"' {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    i += 1;
    let start = i;
    while i < bytes.len() && bytes[i] != b'"' {
        i += 1;
    }
    let value = rest.get(start..i)?.to_string();
    if value.contains("http") || value.contains("://") {
        None
    } else {
        Some(value)
    }
}

fn cross(out: &mut String, workspace: &Path) {
    out.push_str("CROSS · the two IDEs\n");
    out.push_str("The HUD is the mesh WAN IDE. This window is the LAN mirror.\n");
    out.push_str("Attenuation turns a name that drifted back toward the mesh wording.\n");
    let mesh = mesh_voice(workspace);
    if mesh.is_empty() {
        out.push_str("The mesh petal is not on this desk, so there is nothing to attenuate.\n");
        return;
    }
    let mut loud = 0u32;
    for zone in ZONES {
        let Some(heard) = mesh.iter().find(|heard| heard.id == zone.id) else {
            out.push_str(&format!("desk only · {}\n", zone.id));
            loud += 1;
            continue;
        };
        if !heard.label.is_empty() && heard.label != zone.label {
            out.push_str(&format!(
                "attenuate · {} · label · mesh says {}\n",
                zone.id, heard.label
            ));
            loud += 1;
        }
        for tag in zone.tags {
            match heard.tags.iter().find(|(id, _)| id == tag.id) {
                None => {
                    out.push_str(&format!("desk only · {} · {}\n", zone.id, tag.id));
                    loud += 1;
                }
                Some((_, say)) if say != tag.say => {
                    out.push_str(&format!(
                        "attenuate · {} · {} · mesh says {say}\n",
                        zone.id, tag.id
                    ));
                    loud += 1;
                }
                Some(_) => {}
            }
        }
        for (id, say) in &heard.tags {
            if zone.tags.iter().any(|tag| tag.id == id) {
                continue;
            }
            out.push_str(&format!("mesh only · {} · {id} · {say}\n", zone.id));
            loud += 1;
        }
    }
    for heard in &mesh {
        if ZONES.iter().any(|zone| zone.id == heard.id) {
            continue;
        }
        out.push_str(&format!("mesh only · {}\n", heard.id));
        loud += 1;
    }
    out.push_str(
        "The mesh WAN IDE has no page named lower, middle, or upper. Those stay on this LAN mirror.\n",
    );
    if loud == 0 {
        out.push_str("quiet · the zone names already agree.\n");
    } else {
        out.push_str(&format!(
            "loud · {loud} names still differ. This window speaks the mesh wording.\n"
        ));
    }
}

fn middle(out: &mut String, workspace: &Path) {
    out.push_str("MIDDLE · experiments\n");
    let labs = workspace.join("data/gut/live-labs.json");
    match std::fs::read_to_string(&labs) {
        Ok(text) => {
            let Ok(body) = serde_json::from_str::<Value>(&text) else {
                out.push_str("live-labs.json is not readable as JSON.\n");
                return;
            };
            if let Some(law) = body["law"].as_str() {
                out.push_str(law);
                out.push('\n');
            }
            if let Some(n) = body["n"].as_u64() {
                out.push_str(&format!("labs listed · {n}\n"));
            }
            if let Some(labs) = body["labs"].as_array() {
                for lab in labs.iter().take(16) {
                    let id = lab["id"].as_str().unwrap_or("—");
                    let title = lab["title"].as_str().unwrap_or("");
                    out.push_str(&format!("  {id} · {title}\n"));
                }
                if labs.len() > 16 {
                    out.push_str(&format!("  … {} more\n", labs.len() - 16));
                }
            }
        }
        Err(_) => out.push_str("data/gut/live-labs.json is not on this desk.\n"),
    }
    out.push_str("recent runs\n");
    let runs = workspace.join("data/gut/experiment-runs.jsonl");
    let lines = tail_lines(&runs, 48 * 1024, 8);
    if lines.is_empty() {
        out.push_str("  no runs read from data/gut/experiment-runs.jsonl\n");
        return;
    }
    for line in lines {
        let Ok(row) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let lab = row["lab"].as_str().unwrap_or("—");
        let kind = row["kind"].as_str().unwrap_or("");
        out.push_str(&format!("  {lab} · {kind}\n"));
    }
}

fn upper(out: &mut String, workspace: &Path) {
    out.push_str("UPPER · footprint\n");
    let gates = workspace.join("data/zk-public/gate-local.json");
    match std::fs::read_to_string(&gates) {
        Ok(text) => {
            let Ok(body) = serde_json::from_str::<Value>(&text) else {
                out.push_str("gate-local.json is not readable as JSON.\n");
                return;
            };
            if let Some(law) = body["law"].as_str() {
                out.push_str(law);
                out.push('\n');
            }
            if let Some(known) = body["known"].as_array() {
                out.push_str("known\n");
                for place in known.iter().take(12) {
                    let name = place["name"].as_str().unwrap_or("—");
                    out.push_str(&format!("  {name}\n"));
                }
            }
            if let Some(list) = body["gates"].as_array() {
                out.push_str("gates\n");
                for gate in list {
                    let id = gate["id"].as_str().unwrap_or("—");
                    let ring = gate["ring"].as_str().unwrap_or("");
                    let role = gate["role"].as_str().unwrap_or("");
                    out.push_str(&format!("  {id} · {ring} · {role}\n"));
                }
            }
        }
        Err(_) => out.push_str("data/zk-public/gate-local.json is not on this desk.\n"),
    }
    let tree = workspace.join("gardens/proto/footPrint");
    out.push_str("gardens/proto/footPrint\n");
    match std::fs::read_dir(&tree) {
        Ok(dir) => {
            let mut names: Vec<String> = dir
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| !name.starts_with('.'))
                .collect();
            names.sort();
            let n = names.len();
            for name in names.into_iter().take(16) {
                out.push_str(&format!("  {name}\n"));
            }
            if n > 16 {
                out.push_str(&format!("  … {} more\n", n - 16));
            }
        }
        Err(_) => out.push_str("  the footprint tree is not on this desk.\n"),
    }
}

/// The last complete lines of a ledger, without reading the whole file.
fn tail_lines(path: &Path, max_bytes: u64, max_lines: usize) -> Vec<String> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return Vec::new(),
    };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let start = len.saturating_sub(max_bytes);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return Vec::new();
    }
    let mut text = String::new();
    if file.take(max_bytes).read_to_string(&mut text).is_err() {
        return Vec::new();
    }
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    lines
        .into_iter()
        .rev()
        .take(max_lines)
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_desk_does_not_invent_runs() {
        let dir = std::env::temp_dir().join(format!("gaia-mesh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = page(&dir, "middle", &[]);
        assert!(text.contains("not on this desk"), "{text}");
        assert!(text.contains("no runs"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_run_on_disk_is_named() {
        let dir = std::env::temp_dir().join(format!("gaia-mesh-run-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let gut = dir.join("data/gut");
        std::fs::create_dir_all(&gut).unwrap();
        std::fs::write(
            gut.join("experiment-runs.jsonl"),
            "{\"lab\":\"tideglass\",\"kind\":\"render\"}\n",
        )
        .unwrap();
        std::fs::write(
            gut.join("live-labs.json"),
            "{\"law\":\"every run\",\"n\":1,\"labs\":[{\"id\":\"tideglass\",\"title\":\"Tide Glass\"}]}",
        )
        .unwrap();
        let text = page(&dir, "middle", &[]);
        assert!(text.contains("tideglass · Tide Glass"), "{text}");
        assert!(text.contains("tideglass · render"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_upper_face_names_gates_and_skips_coordinates() {
        let dir = std::env::temp_dir().join(format!("gaia-mesh-up-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let zk = dir.join("data/zk-public");
        std::fs::create_dir_all(dir.join("gardens/proto/footPrint")).unwrap();
        std::fs::create_dir_all(&zk).unwrap();
        std::fs::write(dir.join("gardens/proto/footPrint/public"), "").unwrap();
        std::fs::write(
            zk.join("gate-local.json"),
            "{\"law\":\"each gate is its own local\",\"known\":[{\"name\":\"Red Cedar\",\"lat\":1.0}],\"gates\":[{\"id\":\"eastGate\",\"ring\":\"lan\",\"role\":\"forge\",\"lat\":9.9}]}",
        )
        .unwrap();
        let text = page(&dir, "upper", &[]);
        assert!(text.contains("Red Cedar"), "{text}");
        assert!(text.contains("eastGate · lan · forge"), "{text}");
        assert!(!text.contains("9.9"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_hud_body_names_every_zone_and_skips_addresses() {
        let text = page(std::path::Path::new("."), "hud", &[]);
        for face in ["HEAD", "BRAIN", "HEART", "TORSO", "GUT", "ARMS", "LEGS", "FEET"] {
            assert!(text.contains(face), "{text}");
        }
        assert!(text.contains("detroit · wide body L"), "{text}");
        assert!(text.contains("geosync"), "{text}");
        assert!(!text.contains("http"), "{text}");
        assert!(is_zone("heart") && !is_zone("lower"));
        let heart = page(std::path::Path::new("."), "heart", &[("tower", "bearDog", true)]);
        assert!(heart.contains("bearDog · here"), "{heart}");
    }

    #[test]
    fn the_cross_mirror_attenuates_toward_the_mesh_and_drops_addresses() {
        let dir = std::env::temp_dir().join(format!("gaia-mesh-cross-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let petal = dir.join("static/rustscript/src/petals");
        std::fs::create_dir_all(&petal).unwrap();
        std::fs::write(
            petal.join("hud-vitruvian-live.ts"),
            "const ZONES: Zone[] = [\n  {\n    id: \"heart\",\n    label: \"HEART · 4 CHAMBERS\",\n    tags: [\n      { id: \"primals\", href: \"https://nope.example/secret\", say: \"15/15 NUCLEUS\" },\n      { id: \"extra\", href: \"/x\", say: \"only mesh\" },\n    ],\n  },\n];\n",
        )
        .unwrap();
        let text = page(&dir, "cross", &[]);
        assert!(text.contains("LAN mirror"), "{text}");
        assert!(text.contains("attenuate · heart · primals · mesh says 15/15 NUCLEUS"), "{text}");
        assert!(text.contains("mesh only · heart · extra · only mesh"), "{text}");
        assert!(text.contains("lower, middle, or upper"), "{text}");
        assert!(!text.contains("http"), "{text}");
        assert!(!text.contains("nope.example"), "{text}");
        let heart = page(&dir, "heart", &[]);
        assert!(heart.contains("HEART · 4 CHAMBERS"), "{heart}");
        assert!(heart.contains("15/15 NUCLEUS"), "{heart}");
        assert!(!heart.contains("https://"), "{heart}");
        let drawn = organs(&dir);
        let seat = drawn.iter().find(|organ| organ.id == "heart").unwrap();
        assert_eq!(seat.label, "HEART · 4 CHAMBERS");
        assert!((seat.y - 34.0).abs() < 0.1, "{}", seat.y);
        assert!(seat.tags.iter().any(|(id, say)| id == "primals" && say == "15/15 NUCLEUS"));
        assert!(seat.tags.iter().all(|(_, say)| !say.contains("http")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zone_keeps_its_place_and_color_from_the_petal() {
        let dir = std::env::temp_dir().join(format!("gaia-mesh-body-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let petal = dir.join("static/rustscript/src/petals");
        std::fs::create_dir_all(&petal).unwrap();
        std::fs::write(
            petal.join("hud-vitruvian-live.ts"),
            "const ZONES: Zone[] = [\n  {\n    id: \"feet\",\n    label: \"FEET · GROUND\",\n    y: 88,\n    color: \"#112233\",\n    tags: [\n      { id: \"ground\", href: \"https://hidden.example/map\", say: \"left foot · map\" },\n    ],\n  },\n];\n",
        )
        .unwrap();
        let drawn = organs(&dir);
        let feet = drawn.iter().find(|organ| organ.id == "feet").unwrap();
        assert!((feet.y - 88.0).abs() < 0.1, "{}", feet.y);
        assert_eq!(feet.rgb, [0x11, 0x22, 0x33]);
        assert!(feet.tags.iter().any(|(id, say)| id == "ground" && say == "left foot · map"));
        assert!(feet.tags.iter().all(|(_, say)| !say.contains("http") && !say.contains("hidden")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
