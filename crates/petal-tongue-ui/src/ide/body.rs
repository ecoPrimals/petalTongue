// SPDX-License-Identifier: AGPL-3.0-or-later
//! The mesh HUD body, drawn in this window.
//!
//! Eight zones from the petal on this desk. The heart shows the sockets
//! that answered here. Nothing is fetched from the WAN to draw this.

use super::mesh::Organ;
use super::state::NucleusSeat;
use egui::{Align2, Color32, FontId, Pos2, Sense, Stroke, Vec2};

/// Far ring to near ring. The HUD sits in the null between them.
const RINGS: &[&str] = &[
    "geosync",
    "skin",
    "head",
    "brain",
    "heart",
    "guts",
    "metabolism",
    "muscle",
    "ground",
];

const GOLD: Color32 = Color32::from_rgb(253, 224, 71);
const INK: Color32 = Color32::from_rgb(191, 216, 236);
const QUIET: Color32 = Color32::from_rgb(90, 110, 124);

/// Draw the body. A click on a zone returns that zone's id.
pub fn draw(ui: &mut egui::Ui, organs: &[Organ], face: &str, seats: &[NucleusSeat]) -> Option<String> {
    let selected = if super::mesh::is_zone(face) { face } else { "heart" };
    ui.strong("HUD · this window");
    ui.small(
        "petalTongue draws the mesh body from the petal on this desk. Mint on the heart means a socket answered here. Addresses stay on the mesh face.",
    );
    let mut picked = None;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.small("rings");
            for ring in RINGS {
                let lit = ring_lit(ring, selected);
                let color = if lit { GOLD } else { QUIET };
                ui.label(egui::RichText::new(*ring).small().color(color));
            }
        });
        ui.add_space(8.0);
        if let Some(id) = figure(ui, organs, selected) {
            picked = Some(id);
        }
        ui.add_space(12.0);
        ui.vertical(|ui| {
            let Some(organ) = organs.iter().find(|organ| organ.id == selected) else {
                return;
            };
            ui.label(
                egui::RichText::new(&organ.label)
                    .strong()
                    .color(Color32::from_rgb(organ.rgb[0], organ.rgb[1], organ.rgb[2])),
            );
            for (id, say) in &organ.tags {
                ui.label(egui::RichText::new(format!("{id} · {say}")).monospace());
            }
            ui.add_space(6.0);
            match selected {
                "heart" => heart_line(ui, seats),
                "brain" => {
                    ui.small("This window is the desk. The chat and the editor are the brain seat.");
                }
                "gut" => {
                    ui.small("The experiment ledger is the middle page.");
                }
                "legs" => {
                    ui.small("Footprint is the upper page.");
                }
                "feet" => {
                    ui.small("The easel keeps the paintings on this desk.");
                }
                _ => {}
            }
        });
    });
    picked
}

fn ring_lit(ring: &str, zone: &str) -> bool {
    match zone {
        "gut" => ring == "guts",
        "feet" => ring == "ground",
        "arms" | "torso" => ring == "muscle",
        "legs" => ring == "muscle" || ring == "ground",
        other => ring == other,
    }
}

fn heart_line(ui: &mut egui::Ui, seats: &[NucleusSeat]) {
    if seats.is_empty() {
        ui.small("The nucleus has not reported yet.");
        return;
    }
    let here = seats.iter().filter(|seat| seat.here).count();
    ui.small(format!(
        "{here} answered on this desk · {} seated in the report",
        seats.len()
    ));
    for seat in seats {
        let mark = if seat.here { "here" } else { "quiet" };
        let color = if seat.here {
            Color32::from_rgb(108, 208, 176)
        } else {
            Color32::from_rgb(232, 168, 124)
        };
        ui.label(
            egui::RichText::new(format!("{} · {} · {mark}", seat.layer, seat.primal))
                .small()
                .color(color),
        );
    }
}

fn figure(ui: &mut egui::Ui, organs: &[Organ], selected: &str) -> Option<String> {
    let height = 440.0_f32;
    let width = 220.0_f32;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let painter = ui.painter_at(rect);
    let place = |id: &str, side: f32| -> Option<Pos2> {
        let organ = organs.iter().find(|organ| organ.id == id)?;
        let y = rect.top() + rect.height() * (organ.y / 100.0).clamp(0.04, 0.96);
        let x = rect.center().x + side * rect.width() * 0.34;
        Some(Pos2::new(x, y))
    };
    let bone = Stroke::new(1.5_f32, Color32::from_rgb(57, 90, 112));
    let spine = ["head", "brain", "heart", "torso", "gut", "legs", "feet"];
    let points: Vec<Pos2> = spine.iter().filter_map(|id| place(id, 0.0)).collect();
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], bone);
    }
    if let (Some(left), Some(right)) = (place("arms", -1.0), place("arms", 1.0)) {
        painter.line_segment([left, right], bone);
    }
    let mut knots: Vec<(&str, Pos2)> = Vec::new();
    for organ in organs {
        if organ.id == "arms" {
            if let Some(pos) = place("arms", -1.0) {
                knots.push(("arms", pos));
            }
            if let Some(pos) = place("arms", 1.0) {
                knots.push(("arms", pos));
            }
        } else if let Some(pos) = place(organ.id, 0.0) {
            knots.push((organ.id, pos));
        }
    }
    let hover = ui.input(|i| i.pointer.hover_pos()).and_then(|pos| {
        knots
            .iter()
            .find(|(_, loc)| loc.distance(pos) < 16.0)
            .map(|knot| knot.0)
    });
    for (id, pos) in &knots {
        let organ = organs.iter().find(|organ| organ.id == *id);
        let rgb = organ.map(|organ| organ.rgb).unwrap_or([180, 190, 200]);
        let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        let on = *id == selected || hover == Some(*id);
        painter.circle_filled(*pos, if on { 8.0 } else { 6.0 }, fill);
        if on {
            painter.circle_stroke(*pos, 11.0, Stroke::new(1.5_f32, GOLD));
        }
        let label = match *id {
            "arms" if pos.x < rect.center().x => "L",
            "arms" => "arms",
            other => other,
        };
        let align = if pos.x < rect.center().x - 8.0 {
            Align2::RIGHT_CENTER
        } else if pos.x > rect.center().x + 8.0 {
            Align2::LEFT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        let at = if (pos.x - rect.center().x).abs() < 8.0 {
            *pos + Vec2::new(14.0, 0.0)
        } else if pos.x < rect.center().x {
            *pos + Vec2::new(-12.0, 0.0)
        } else {
            *pos + Vec2::new(12.0, 0.0)
        };
        painter.text(at, align, label, FontId::monospace(11.0), INK);
    }
    if response.clicked() {
        hover.map(str::to_string)
    } else {
        None
    }
}
