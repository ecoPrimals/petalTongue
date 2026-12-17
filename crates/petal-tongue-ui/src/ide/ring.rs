// SPDX-License-Identifier: AGPL-3.0-or-later
//! The seventeen primals, drawn by this window.
//!
//! Links cross an empty center. That center is Gaia. A node is mint when
//! its socket answered on this desk, and dim when this desk has not seen it.

use super::state::NucleusSeat;
use super::through::{self, RING};
use egui::{Align2, Color32, FontId, Pos2, Sense, Stroke, Vec2};

const MINT: Color32 = Color32::from_rgb(108, 208, 176);
const DIM: Color32 = Color32::from_rgb(90, 110, 124);
const PEACH: Color32 = Color32::from_rgb(232, 168, 124);

/// Draw the ring and the live sockets beside it.
pub fn draw(ui: &mut egui::Ui, seats: &[NucleusSeat]) {
    ui.strong("NUCLEUS · this window");
    ui.small(
        "petalTongue draws the ring. biomeOS asks the loopback doors again when this page opens. Mint answered. Peach is seated and quiet.",
    );
    let names = RING;
    let seated = through::links(names, through::STRUCTURAL);
    let size = ui.available_width().min(520.).max(280.);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = size * 0.31;
    let nodes: Vec<(&str, Pos2, Vec2)> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let dir = Vec2::angled(
                std::f32::consts::TAU * i as f32 / names.len() as f32 - std::f32::consts::FRAC_PI_2,
            );
            (*name, center + radius * dir, dir)
        })
        .collect();
    let hover = ui.input(|i| i.pointer.hover_pos()).and_then(|pos| {
        nodes
            .iter()
            .find(|(_, loc, _)| loc.distance(pos) < 18.)
            .map(|node| node.0)
    });
    painter.circle_stroke(center, radius, Stroke::new(1.0_f32, Color32::from_rgb(57, 90, 112)));
    let hole = radius * 0.16;
    painter.circle_stroke(center, hole, Stroke::new(1.0_f32, Color32::from_rgb(36, 58, 72)));
    for edge in &seated {
        let Some(from) = nodes.iter().find(|node| node.0 == edge.from) else {
            continue;
        };
        let Some(to) = nodes.iter().find(|node| node.0 == edge.to) else {
            continue;
        };
        let active = hover.is_some_and(|name| name == from.0 || name == to.0);
        let color = if active {
            PEACH
        } else {
            match edge.kind {
                "context" => Color32::from_rgb(70, 140, 120),
                "ai" => Color32::from_rgb(120, 96, 70),
                _ => Color32::from_rgb(49, 90, 107),
            }
        };
        let stroke = Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, color);
        let outward = |pos: Pos2| {
            let dir = pos - center;
            if dir.length() < 1. {
                center
            } else {
                center + dir.normalized() * hole
            }
        };
        let start = from.1 + (center - from.1).normalized() * 8.;
        let tip = to.1 + (center - to.1).normalized() * 8.;
        painter.line_segment([start, outward(from.1)], stroke);
        let into = (tip - outward(to.1)).normalized();
        painter.line_segment([outward(to.1), tip], stroke);
        for sign in [-1., 1.] {
            painter.line_segment([tip, tip - into * 7. + into.rot90() * sign * 3.], stroke);
        }
    }
    painter.text(
        center,
        Align2::CENTER_CENTER,
        "gaia",
        FontId::monospace(11.),
        Color32::from_rgb(120, 150, 168),
    );
    for (name, pos, dir) in &nodes {
        let color = match seen(seats, name) {
            Some(true) => MINT,
            Some(false) => PEACH,
            None => DIM,
        };
        let color = if hover == Some(*name) { PEACH } else { color };
        painter.circle_filled(*pos, 5., color);
        painter.text(
            *pos + *dir * 14.,
            if dir.x > 0.28 {
                Align2::LEFT_CENTER
            } else if dir.x < -0.28 {
                Align2::RIGHT_CENTER
            } else {
                Align2::CENTER_CENTER
            },
            *name,
            FontId::monospace(12.),
            Color32::from_rgb(191, 216, 236),
        );
    }
    ui.label(format!(
        "17 primals · {} links · null is Gaia",
        seated.len()
    ));
    ui.small("Degree at least 3. petalTongue is context. biomeOS neural API is the AI link.");
    ui.add_space(8.);
    for name in names {
        let mark = match seen(seats, name) {
            Some(true) => "present",
            Some(false) => "quiet",
            None => "unreported",
        };
        ui.horizontal(|ui| {
            ui.colored_label(
                match mark {
                    "present" => MINT,
                    "quiet" => PEACH,
                    _ => DIM,
                },
                *name,
            );
            ui.small(mark);
        });
    }
}

fn seen(seats: &[NucleusSeat], name: &str) -> Option<bool> {
    seats
        .iter()
        .find(|seat| seat.primal.eq_ignore_ascii_case(name))
        .map(|seat| seat.here)
}
