// SPDX-License-Identifier: AGPL-3.0-or-later
//! The easel, in this window.
//!
//! Existing paintings can be looked at. Strokes stay on one desk canvas,
//! `paintings/easel-desk.png`, and only when Keep is pressed. Nothing else
//! in that folder is written.

use std::path::{Path, PathBuf};

use egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, Vec2};
use image::{Rgba, RgbaImage};

const DESK: &str = "easel-desk.png";

/// The one file Keep writes.
pub fn desk_file(workspace: &Path) -> PathBuf {
    workspace.join("paintings").join(DESK)
}

/// The painting surface.
pub fn page(ui: &mut egui::Ui, workspace: &str) {
    ui.strong("EASEL · this window");
    ui.small("Look at a painting. Strokes stay here until Keep writes paintings/easel-desk.png.");
    let root = Path::new(workspace);
    let found = paintings(root);
    let id = egui::Id::new(("easel", workspace));
    let mut picked = ui
        .ctx()
        .data(|d| d.get_temp::<String>(id).unwrap_or_default());
    if picked.is_empty() {
        if let Some(first) = found.first() {
            picked.clone_from(first);
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, picked.clone()));

    let strokes_id = egui::Id::new(("easel-strokes", workspace));
    draw_canvas(ui, root, &picked, &found, strokes_id, workspace);
    egui::ScrollArea::vertical()
        .id_salt("easel-names")
        .max_height(120.0)
        .show(ui, |ui| {
            for name in &found {
                if ui.selectable_label(picked == *name, name).clicked() {
                    picked.clone_from(name);
                    ui.ctx().data_mut(|d| d.insert_temp(id, picked.clone()));
                }
            }
        });
}

fn draw_canvas(
    ui: &mut egui::Ui,
    root: &Path,
    picked: &str,
    found: &[String],
    strokes_id: egui::Id,
    workspace: &str,
) {
    let mut strokes = ui
        .ctx()
        .data(|d| d.get_temp::<Vec<Vec<[f32; 2]>>>(strokes_id).unwrap_or_default());
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(720.), 420.), Sense::click_and_drag());
    if let Some(name) = found.iter().find(|name| name.as_str() == picked) {
        paint_image(ui, root.join("paintings").join(name), rect);
    } else {
        ui.painter().rect_filled(rect, 0., Color32::from_rgb(12, 14, 16));
    }
    if response.drag_started() {
        strokes.push(Vec::new());
    }
    if response.dragged()
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(line) = strokes.last_mut()
    {
        line.push([pos.x - rect.left(), pos.y - rect.top()]);
    }
    let painter = ui.painter_at(rect);
    for line in &strokes {
        let points: Vec<Pos2> = line
            .iter()
            .map(|p| pos2_in(rect, *p))
            .collect();
        if points.len() >= 2 {
            painter.add(egui::Shape::line(
                points,
                Stroke::new(2.0_f32, Color32::from_rgb(212, 165, 116)),
            ));
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(strokes_id, strokes.clone()));
    ui.horizontal(|ui| {
        if ui.button("Clear strokes").clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(strokes_id, Vec::<Vec<[f32; 2]>>::new()));
        }
        if ui.button("Keep").clicked() {
            let note = keep(root, &picked, &strokes, rect);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("easel-note", workspace)), note));
        }
        if let Some(note) = ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new(("easel-note", workspace)))) {
            ui.small(note);
        }
    });
}

fn pos2_in(rect: Rect, point: [f32; 2]) -> Pos2 {
    egui::pos2(rect.left() + point[0], rect.top() + point[1])
}

fn paintings(root: &Path) -> Vec<String> {
    let dir = root.join("paintings");
    let mut names = Vec::new();
    let Ok(read) = std::fs::read_dir(dir) else {
        return names;
    };
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
            names.push(name);
        }
    }
    names.sort();
    names
}

fn paint_image(ui: &mut egui::Ui, path: PathBuf, rect: Rect) {
    let key = path.to_string_lossy().to_string();
    let texture = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new(("easel-tex", &key))));
    let texture = if let Some(texture) = texture {
        texture
    } else {
        let Ok(img) = image::open(&path) else {
            return;
        };
        let img = img.to_rgba8();
        let (w, h) = img.dimensions();
        let color = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
        let handle = ui.ctx().load_texture(key.clone(), color, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("easel-tex", &key)), handle.clone()));
        handle
    };
    ui.painter().image(texture.id(), rect, Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)), Color32::WHITE);
}

fn keep(root: &Path, picked: &str, strokes: &[Vec<[f32; 2]>], view: Rect) -> String {
    let width = 800u32;
    let height = 460u32;
    let mut image = RgbaImage::from_pixel(width, height, Rgba([12, 14, 16, 255]));
    if !picked.is_empty() {
        if let Ok(base) = image::open(root.join("paintings").join(picked)) {
            let base = base.resize_exact(width, height, image::imageops::FilterType::Triangle);
            image = base.to_rgba8();
        }
    }
    for line in strokes {
        for pair in line.windows(2) {
            stroke(
                &mut image,
                scale(pair[0], view, width, height),
                scale(pair[1], view, width, height),
            );
        }
    }
    let dest = desk_file(root);
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match image.save(&dest) {
        Ok(()) => format!("kept {}", dest.display()),
        Err(e) => format!("could not keep the canvas ({e})"),
    }
}

fn scale(point: [f32; 2], view: Rect, width: u32, height: u32) -> (i32, i32) {
    let x = if view.width() <= 1. { 0. } else { point[0] / view.width() };
    let y = if view.height() <= 1. { 0. } else { point[1] / view.height() };
    (
        (x.clamp(0., 1.) * width as f32) as i32,
        (y.clamp(0., 1.) * height as f32) as i32,
    )
}

fn stroke(image: &mut RgbaImage, mut a: (i32, i32), b: (i32, i32)) {
    let dx = (b.0 - a.0).abs();
    let dy = (b.1 - a.1).abs();
    let sx = if a.0 < b.0 { 1 } else { -1 };
    let sy = if a.1 < b.1 { 1 } else { -1 };
    let mut err = dx - dy;
    loop {
        if let Some(pixel) = image.get_pixel_mut_checked(a.0 as u32, a.1 as u32) {
            *pixel = Rgba([212, 165, 116, 255]);
        }
        if a == b {
            break;
        }
        let e2 = err * 2;
        if e2 > -dy {
            err -= dy;
            a.0 += sx;
        }
        if e2 < dx {
            err += dx;
            a.1 += sy;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_names_one_desk_file() {
        let path = desk_file(Path::new(r"N:\Gaia"));
        assert!(path.ends_with(format!("paintings{DESK}")) || path.ends_with(Path::new("paintings").join(DESK)));
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some(DESK));
    }
}
