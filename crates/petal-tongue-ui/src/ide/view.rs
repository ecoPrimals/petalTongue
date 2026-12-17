// SPDX-License-Identifier: AGPL-3.0-or-later
//! What the Gaia IDE window shows.
//!
//! One function, [`draw`], from the state to the screen. It changes the
//! state only where the user typed or clicked, and returns what the link
//! should be asked for.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

use egui::{
    Align, Color32, Key, Layout, Modifiers, Pos2, RichText, Rounding, ScrollArea, Stroke, TextEdit,
};

use super::state::{
    Action, Buffer, Change, ChangeReport, Dir, GitChanges, Item, Picture, Proposal, Server, State,
    Step, StepState,
};

/// The most lines of a proposed change shown in the chat. The whole of it
/// is seen in the editor once applied.
const DIFF_LINES: usize = 24;
/// The most characters of a tool's result shown in the chat.
const RESULT_CHARS: usize = 4000;

/// φ. The page is the large share, the chat the next, the tree the small one.
const PHI: f32 = 1.618_034;

/// Tree, page, and chat widths. They sum to `width`, and each is φ times the next smaller.
pub fn golden_columns(width: f32) -> (f32, f32, f32) {
    let sum = PHI * PHI + PHI + 1.0;
    let tree = width / sum;
    let chat = width * PHI / sum;
    let page = width * PHI * PHI / sum;
    (tree, page, chat)
}

/// Tree and chat widths for this frame.
///
/// The first open uses the golden shares. A drag is kept as a fraction of the
/// window, so it survives a resize and a long filename cannot push it back.
/// Side panels are not used: egui stores their content width, and that width
/// is what snapped the chat to half the screen.
fn column_widths(ctx: &egui::Context, span: egui::Rect) -> (f32, f32) {
    let full = span.width().max(1.0);
    let (tree_share, _, chat_share) = golden_columns(full);
    let tree = held_column(
        ctx,
        egui::Id::new("ide_tree"),
        full,
        tree_share,
        140.0,
        0.34,
        true,
        span,
    );
    let chat = held_column(
        ctx,
        egui::Id::new("ide_chat"),
        full,
        chat_share,
        200.0,
        0.38,
        false,
        span,
    );
    remember_column(ctx, egui::Id::new("ide_tree"), full, tree);
    remember_column(ctx, egui::Id::new("ide_chat"), full, chat);
    fit_page(tree, chat, full)
}

/// Keep a readable page when the window is narrower than the two saved sides.
fn fit_page(mut tree: f32, mut chat: f32, full: f32) -> (f32, f32) {
    let min_page = 180.0;
    let over = tree + chat + min_page - full;
    if over > 0.0 {
        let sum = (tree + chat).max(1.0);
        tree = (tree - over * tree / sum).max(48.0);
        chat = (chat - over * chat / sum).max(48.0);
    }
    (tree, chat)
}

fn held_column(
    ctx: &egui::Context,
    id: egui::Id,
    full: f32,
    share: f32,
    min: f32,
    max_frac: f32,
    from_left: bool,
    span: egui::Rect,
) -> f32 {
    let saved_frac = ctx.data_mut(|d| d.get_persisted::<f32>(id.with("phi-frac")));
    let mut width = match saved_frac {
        Some(frac) => frac * full,
        None => share,
    };
    if let Some(response) = ctx.read_response(id.with("phi-resize")) {
        if response.dragged() {
            if let Some(pointer) = response.interact_pointer_pos() {
                width = if from_left {
                    pointer.x - span.left()
                } else {
                    span.right() - pointer.x
                };
            }
        }
    }
    width.clamp(min, (full * max_frac).max(min))
}

fn remember_column(ctx: &egui::Context, id: egui::Id, full: f32, width: f32) {
    ctx.data_mut(|d| d.insert_persisted(id.with("phi-frac"), width / full.max(1.0)));
}

fn column_ui(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    salt: &str,
    fill: bool,
    add: impl FnOnce(&mut egui::Ui),
) {
    if fill {
        ui.painter().rect_filled(rect, 0.0, ui.visuals().panel_fill);
    }
    let inner = if rect.width() > 16.0 && rect.height() > 12.0 {
        rect.shrink2(egui::vec2(6.0, 4.0))
    } else {
        rect
    };
    ui.scope_builder(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::Min)),
        |ui| {
            ui.set_clip_rect(rect);
            ui.set_max_width(ui.available_width());
            add(ui);
        },
    );
}

fn seam(ui: &mut egui::Ui, x: f32, span: egui::Rect, id: egui::Id) {
    let grab = ui.style().interaction.resize_grab_radius_side.max(8.0);
    let hit = egui::Rect::from_x_y_ranges((x - grab)..=(x + grab), span.y_range());
    let _ = ui.with_layer_id(egui::LayerId::new(egui::Order::Foreground, id), |ui| {
        let response = ui.interact(hit, id, egui::Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        let stroke = if response.dragged() {
            ui.visuals().widgets.active.fg_stroke
        } else if response.hovered() {
            ui.visuals().widgets.hovered.fg_stroke
        } else {
            ui.visuals().widgets.noninteractive.bg_stroke
        };
        ui.painter()
            .vline(ui.painter().round_to_pixel_center(x), span.y_range(), stroke);
    });
}

/// Draw the window. Returns what to ask the server for.
pub fn draw(ctx: &egui::Context, state: &mut State) -> Vec<Action> {
    draw_in(ctx, state, true)
}

/// Draw the window. `chrome` false leaves the title and the page row to the host,
/// so Lower Willis Desktop and this face are one IDE.
pub fn draw_in(ctx: &egui::Context, state: &mut State, chrome: bool) -> Vec<Action> {
    let mut actions = Vec::new();

    if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
        actions.extend(state.save_current());
    }
    crate::ide::paste::take(ctx, state);

    if chrome {
        top_bar(ctx, state, &mut actions);
    }
    status_bar(ctx, state, &mut actions);
    if state.shell_open {
        shell_panel(ctx, state, &mut actions);
    }

    if matches!(state.server, Server::Ready(_)) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let span = ui.max_rect();
            let (tree_w, chat_w) = column_widths(ctx, span);
            let tree_rect = egui::Rect::from_min_max(
                span.min,
                egui::pos2((span.left() + tree_w).min(span.right()), span.bottom()),
            );
            let chat_rect = egui::Rect::from_min_max(
                egui::pos2((span.right() - chat_w).max(tree_rect.right()), span.top()),
                span.max,
            );
            let page_rect = egui::Rect::from_min_max(tree_rect.right_top(), chat_rect.left_bottom());
            column_ui(ui, tree_rect, "ide_col_tree", true, |ui| {
                tree_panel(ui, state, &mut actions)
            });
            column_ui(ui, page_rect, "ide_col_page", false, |ui| {
                editor_panel(ui, state, &mut actions, chrome)
            });
            column_ui(ui, chat_rect, "ide_col_chat", true, |ui| {
                chat_panel(ui, state, &mut actions)
            });
            seam(ui, tree_rect.right(), span, egui::Id::new("ide_tree").with("phi-resize"));
            seam(ui, chat_rect.left(), span, egui::Id::new("ide_chat").with("phi-resize"));
        });
    } else {
        egui::CentralPanel::default().show(ctx, |ui| no_server(ui, state, &mut actions));
    }
    actions
}

/// The sizes of the window's text, in both the dark and the light theme.
/// egui's own sizes are made for small tool panels; an editor is read for
/// hours.
pub fn style(ctx: &egui::Context) {
    use egui::{FontFamily, FontId, TextStyle};
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(22.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(14.5, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(14.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(12.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(13.5, FontFamily::Monospace),
            ),
        ]
        .into();
    });
}

/// Text in the fixed-width font, a little smaller than the editor's: for
/// commands, results and the lines of a change, where columns matter.
fn fixed(text: impl Into<String>) -> RichText {
    RichText::new(text).font(egui::FontId::monospace(12.0))
}

fn green(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(110, 200, 130)
    } else {
        Color32::from_rgb(20, 120, 50)
    }
}

fn top_bar(ctx: &egui::Context, state: &mut State, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::top("ide_top").show(ctx, |ui| {
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("lower willis").strong());
            if let Some(forward) = die(ui, state.die_step) {
                state.walk_die(forward);
            }
            if !state.nucleus.line().is_empty() {
                ui.label(RichText::new(state.nucleus.line()).small())
                    .on_hover_text(format!(
                        "{} · the HUD is the upper face",
                        if state.nucleus.seat.is_empty() {
                            "nucleus"
                        } else {
                            state.nucleus.seat.as_str()
                        }
                    ));
            }
            ui.separator();

            if matches!(state.server, Server::Ready(_)) {
                ui.label("folder");
                let typed = ui.add(
                    TextEdit::singleline(&mut state.workspace_typed)
                        .desired_width(360.0)
                        .hint_text("a folder to work in"),
                );
                if typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    let wanted = state.workspace_typed.clone();
                    actions.extend(state.set_workspace(&wanted));
                }
                if state.roots.len() > 1 {
                    let mut picked = None;
                    egui::ComboBox::from_id_salt("ide_roots")
                        .selected_text("folders")
                        .show_ui(ui, |ui| {
                            for root in &state.roots {
                                if ui
                                    .selectable_label(*root == state.workspace, root)
                                    .clicked()
                                {
                                    picked = Some(root.clone());
                                }
                            }
                        });
                    if let Some(root) = picked {
                        actions.extend(state.set_workspace(&root));
                    }
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (text, about) = brain_pill(state);
                ui.label(RichText::new(text).small()).on_hover_text(about);
            });
        });
        ui.add_space(3.0);
    });
}

/// The pips of a die face, on a 3 by 3 grid. Face 1 is the center pip alone.
const DIE_PIPS: [&[(f32, f32)]; 6] = [
    &[(1.0, 1.0)],
    &[(0.0, 0.0), (2.0, 2.0)],
    &[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)],
    &[(0.0, 0.0), (2.0, 0.0), (0.0, 2.0), (2.0, 2.0)],
    &[(0.0, 0.0), (2.0, 0.0), (1.0, 1.0), (0.0, 2.0), (2.0, 2.0)],
    &[(0.0, 0.0), (0.0, 1.0), (0.0, 2.0), (2.0, 0.0), (2.0, 1.0), (2.0, 2.0)],
];

/// The local bingo die. `Some(true)` walks forward, `Some(false)` steps back.
/// The one-dot face is the free space.
fn die(ui: &mut egui::Ui, step: usize) -> Option<bool> {
    let face = if step == 0 {
        1
    } else {
        ((step - 1) % 5) + 2
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        Rounding::same(5.0),
        Color32::from_rgb(20, 12, 34),
        Stroke::new(1.0_f32, Color32::from_rgb(167, 139, 250)),
    );
    let pips = DIE_PIPS[face - 1];
    for (col, row) in pips {
        let at = Pos2::new(
            rect.left() + 6.0 + col * 8.0,
            rect.top() + 6.0 + row * 8.0,
        );
        let free = face == 1;
        painter.circle_filled(
            at,
            if free { 3.0 } else { 2.0 },
            if free {
                Color32::from_rgb(253, 230, 138)
            } else {
                Color32::from_rgb(233, 213, 255)
            },
        );
    }
    if face != 1 {
        painter.circle_stroke(
            rect.center(),
            3.0,
            Stroke::new(1.0_f32, Color32::from_rgb(253, 230, 138)),
        );
    }
    let response = response.on_hover_text(if step == 0 {
        "Free space. The one dot. Click to open the first file."
    } else {
        "Click to walk to the next file. Shift-click steps back. The center ring is the free space."
    });
    if response.clicked() {
        Some(!ui.input(|input| input.modifiers.shift))
    } else {
        None
    }
}

/// The footer mark for the tool hub, in the same words OpenCode uses.
fn mcp_mark(state: &State) -> &'static str {
    match state.via.as_str() {
        "squirrel" => "1 MCP",
        "" => "MCP …",
        _ => "0 MCP",
    }
}

/// What the footer mark means.
fn mcp_about(state: &State) -> &'static str {
    match state.via.as_str() {
        "squirrel" => "Squirrel is connected. It is the tool hub for this desk.",
        "" => "Waiting to hear whether Squirrel is carrying the models.",
        _ => "The model engine is answering directly. Squirrel is not carrying this chat.",
    }
}

/// The words at the top right: how Gaia is reached, and what that means.
pub fn brain_pill(state: &State) -> (String, &'static str) {
    match &state.server {
        Server::Connecting => (
            "looking for the IDE's server…".to_string(),
            "The window is asking the IDE's server on this device what it has.",
        ),
        Server::Offline(_) => (
            "no server".to_string(),
            "The IDE's server on this device did not answer.",
        ),
        Server::Ready(_) if state.via == "squirrel" => (
            format!("brain: squirrel · {} models", state.models.len()),
            "Gaia is asked through squirrel, which chooses where each model runs. \
             The models counted are the ones that can use tools.",
        ),
        Server::Ready(_) if state.via.is_empty() => (
            "asking for the models…".to_string(),
            "The server is there; its list of models has not come yet.",
        ),
        Server::Ready(_) => (
            format!("engine · {} models", state.models.len()),
            "Gaia is asked at the model engine on this device directly, not through squirrel. \
             The models counted are the ones that can use tools.",
        ),
    }
}

fn status_bar(ctx: &egui::Context, state: &mut State, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::bottom("ide_status").show(ctx, |ui| {
        ui.horizontal(|ui| {
            if ui.selectable_label(state.shell_open, "terminal").clicked() {
                state.shell_open = !state.shell_open;
                if state.shell_open {
                    actions.push(Action::ShellOpen);
                }
            }
            ui.separator();
        });
        ui.horizontal(|ui| match state.buffer() {
            Some(buffer) => {
                ui.label(RichText::new(&buffer.path).small());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (text, colour) = if buffer.mtime.is_none() && !buffer.dirty() {
                        ("empty, not on disk", ui.visuals().weak_text_color())
                    } else if buffer.dirty() {
                        ("changed — Ctrl+S saves", ui.visuals().warn_fg_color)
                    } else {
                        ("saved", ui.visuals().weak_text_color())
                    };
                    ui.label(RichText::new(text).small().color(colour));
                    if let Some((line, column)) = state.cursor {
                        ui.label(
                            RichText::new(format!("Ln {line}, Col {column}"))
                                .small()
                                .weak(),
                        );
                    }
                });
            }
            None => {
                ui.label(RichText::new(short_name(&state.workspace)).small())
                    .on_hover_text(&state.workspace);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(mcp_mark(state)).small().weak())
                        .on_hover_text(mcp_about(state));
                });
            }
        });
    });
}

fn no_server(ui: &mut egui::Ui, state: &State, actions: &mut Vec<Action>) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        ui.set_max_width(640.0);
        match &state.server {
            Server::Offline(why) => {
                ui.heading("The IDE's server is not answering");
                ui.add_space(8.0);
                ui.label(why);
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "This window is the face; `gaia-ide` is the part that reads files and \
                         reaches Gaia. Start it, then look again.",
                    )
                    .weak(),
                );
                ui.add_space(12.0);
                if ui.button("Look again").clicked() {
                    actions.push(Action::Connect);
                }
            }
            _ => {
                ui.heading("Looking for the IDE's server…");
            }
        }
    });
    if matches!(state.server, Server::Offline(_)) {
        super::desk_records::offline_records(ui, &state.workspace);
    }
}

// ───────────────────────────── the file tree ─────────────────────────────

fn tree_panel(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    ui.set_max_width(ui.available_width());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(short_name(&state.workspace)).strong())
            .on_hover_text(&state.workspace);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .small_button("reread")
                .on_hover_text("Read the folders again from disk")
                .clicked()
            {
                actions.extend(state.open_workspace());
            }
        });
    });
    ui.separator();
    changes_block(ui, state, actions);
    ui.separator();

    let mut wants = Vec::new();
    let current = state.buffer().map(|b| b.path.clone());
    ScrollArea::both()
        .id_salt("ide_tree_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            tree(
                ui,
                &state.dirs,
                &state.workspace,
                current.as_deref(),
                &mut wants,
            );
        });
    for want in wants {
        match want {
            Want::List(path) => actions.extend(state.want_listing(&path)),
            Want::File(path) => actions.extend(state.want_file(&path)),
        }
    }
}

enum Want {
    List(String),
    File(String),
}

/// The files that differ from the last commit, above the tree.
fn changes_block(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    let title = match &state.changes {
        GitChanges::Ready(report) if !report.files.is_empty() => {
            format!("Changes ({})", report.files.len())
        }
        _ => "Changes".to_string(),
    };
    let mut open_these = Vec::new();
    let mut stage_these = Vec::new();
    egui::CollapsingHeader::new(RichText::new(title).strong())
        .default_open(true)
        .id_salt("ide_changes")
        .show(ui, |ui| match &state.changes {
            GitChanges::Unknown | GitChanges::Loading => {
                ui.weak("reading…");
            }
            GitChanges::NotARepo => {
                ui.weak("This folder is not in a git repository.");
            }
            GitChanges::Failed(why) => {
                ui.colored_label(ui.visuals().error_fg_color, why);
            }
            GitChanges::Ready(report) => {
                ui.weak(changes_line(report));
                if report.files.is_empty() {
                    ui.weak("Nothing changed since the last commit.");
                }
                ScrollArea::vertical()
                    .id_salt("ide_changes_scroll")
                    .auto_shrink([false, false])
                    .max_height(180.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for file in &report.files {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if file.staged == '.' && ui.small_button("stage").clicked() {
                                    stage_these.push(file.path.clone());
                                }
                                let label = format!("{}  {}", file.word(), file.path);
                                if ui
                                    .add(
                                        egui::Label::new(label)
                                            .truncate()
                                            .sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                    && let Some(repo) = &report.repo
                                {
                                    open_these.push(file.full(repo));
                                }
                            });
                        }
                    });
                if report.clipped {
                    ui.weak("More files changed than are listed.");
                }
            }
        });
    for path in open_these {
        actions.extend(state.want_file(&path));
    }
    for path in stage_these {
        actions.push(Action::Stage(path));
    }
    let can_commit = matches!(&state.changes, GitChanges::Ready(report) if report.repo.is_some());
    if can_commit {
        ui.add(
            TextEdit::singleline(&mut state.commit_message)
                .desired_width(ui.available_width().min(220.))
                .hint_text("Commit what is staged"),
        );
        let message = state.commit_message.trim().to_string();
        if ui.button("Commit staged").clicked() && !message.is_empty() {
            state.commit_message.clear();
            actions.push(Action::Commit(message));
        }
        if !state.git_note.is_empty() {
            ui.small(&state.git_note);
        }
    }
}

fn shell_panel(ctx: &egui::Context, state: &mut State, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::bottom("ide_shell")
        .exact_height(168.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("terminal");
                ui.small("the server's shell, in this workspace");
            });
            ScrollArea::vertical()
                .id_salt("ide_shell_log")
                .stick_to_bottom(true)
                .max_height(110.0)
                .show(ui, |ui| {
                    ui.monospace(&state.shell_log);
                });
            let send = ui.input(|i| i.key_pressed(Key::Enter))
                && ui.memory(|m| m.focused().is_some());
            ui.horizontal(|ui| {
                let edit = ui.add(
                    TextEdit::singleline(&mut state.shell_line)
                        .desired_width(ui.available_width() - 70.)
                        .hint_text("a line for the shell"),
                );
                let go = ui.button("send").clicked() || (send && edit.has_focus());
                if go && !state.shell_line.is_empty() {
                    let line = std::mem::take(&mut state.shell_line);
                    actions.push(Action::ShellLine(line));
                }
            });
        });
}

fn changes_line(report: &ChangeReport) -> String {
    let mut line = report
        .branch
        .clone()
        .unwrap_or_else(|| "no branch".to_string());
    if report.ahead > 0 {
        let _ = write!(line, " · {} to push", report.ahead);
    }
    if report.behind > 0 {
        let _ = write!(line, " · {} to pull", report.behind);
    }
    line
}

fn tree(
    ui: &mut egui::Ui,
    dirs: &BTreeMap<String, Dir>,
    path: &str,
    current: Option<&str>,
    wants: &mut Vec<Want>,
) {
    match dirs.get(path) {
        None => {
            wants.push(Want::List(path.to_string()));
            ui.weak("reading…");
        }
        Some(Dir::Loading) => {
            ui.weak("reading…");
        }
        Some(Dir::Failed(why)) => {
            ui.colored_label(ui.visuals().error_fg_color, why);
        }
        Some(Dir::Listed(entries)) if entries.is_empty() => {
            ui.weak("(empty)");
        }
        Some(Dir::Listed(entries)) => {
            for entry in entries {
                if entry.is_dir {
                    egui::CollapsingHeader::new(&entry.name)
                        .id_salt(&entry.path)
                        .show(ui, |ui| tree(ui, dirs, &entry.path, current, wants));
                } else if ui
                    .selectable_label(current == Some(entry.path.as_str()), &entry.name)
                    .clicked()
                {
                    wants.push(Want::File(entry.path.clone()));
                }
            }
        }
    }
}

fn short_name(path: &str) -> &str {
    match path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next() {
        Some(name) if !name.is_empty() => name,
        _ => path,
    }
}

/// The terminal's pages, in the same window as the editor.
fn pages(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    ui.horizontal_wrapped(|ui| {
        for (label, cmd) in [
            ("home", "home"),
            ("full", "full"),
            ("foundation", "foundation"),
            ("experiments", "experiments"),
            ("nucleus", "nucleus"),
            ("easel", "easel"),
            ("lineage", "body"),
            ("lower", "mesh lower"),
            ("middle", "mesh middle"),
            ("upper", "mesh upper"),
            ("hud", "mesh hud"),
            ("cross", "mesh cross"),
            ("editor", ""),
        ] {
            let on = if cmd.is_empty() {
                state.board.is_empty()
            } else {
                state.board == cmd || (cmd == "body" && state.board.starts_with("thread "))
            };
            if ui.selectable_label(on, label).clicked() {
                if cmd.is_empty() {
                    state.board.clear();
                } else if let Some(face) = cmd.strip_prefix("mesh ") {
                    show_mesh(state, face);
                } else {
                    open_page(state, actions, cmd);
                }
            }
        }
    });
    ui.separator();
    let hud_face = state
        .board
        .strip_prefix("mesh ")
        .filter(|face| *face == "hud" || *face == "cross" || crate::ide::mesh::is_zone(face))
        .map(str::to_string);
    if let Some(face) = hud_face {
        ui.horizontal_wrapped(|ui| {
            for (id, label) in crate::ide::mesh::zone_buttons() {
                if ui.selectable_label(face == *id, *label).clicked() {
                    show_mesh(state, id);
                }
            }
        });
    }
}

fn show_mesh(state: &mut State, face: &str) {
    let seats: Vec<(&str, &str, bool)> = state
        .nucleus
        .seats
        .iter()
        .map(|seat| (seat.layer.as_str(), seat.primal.as_str(), seat.here))
        .collect();
    state.board = format!("mesh {face}");
    state.board_text = crate::ide::mesh::page(std::path::Path::new(&state.workspace), face, &seats);
}

/// Open a page from the host's single navigation row.
pub fn choose(state: &mut State, actions: &mut Vec<Action>, command: &str) {
    if command.is_empty() {
        state.board.clear();
        return;
    }
    if let Some(face) = command.strip_prefix("mesh ") {
        show_mesh(state, face);
    } else {
        open_page(state, actions, command);
    }
}

fn open_page(state: &mut State, actions: &mut Vec<Action>, command: &str) {
    state.board = command.to_string();
    if command == "nucleus" {
        actions.push(Action::Seats);
    }
    if matches!(command, "foundation" | "experiments" | "nucleus" | "easel") {
        state.board_text.clear();
        return;
    }
    state.board_text = "reading…".to_string();
    actions.push(Action::Willis(command.to_string()));
}

// ─────────────────────────────── the editor ──────────────────────────────

fn editor_panel(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>, chrome: bool) {
    if matches!(state.server, Server::Ready(_)) && !state.asked_home && state.buffers.is_empty()
    {
        state.asked_home = true;
        open_page(state, actions, "home");
    }
    if chrome {
        pages(ui, state, actions);
    }
    if !state.board.is_empty() {
        if state.board == "body" || state.board.starts_with("thread ") {
            ui.horizontal_wrapped(|ui| {
                ui.label("thread");
                for n in 1..=10 {
                    let cmd = format!("thread {n}");
                    if ui.selectable_label(state.board == cmd, n.to_string()).clicked() {
                        open_page(state, actions, &cmd);
                    }
                }
            });
        }
        super::desk_records::working_note(ui, state, actions);
        if state.board == "foundation" {
            let id = egui::Id::new(("foundation-search", &state.workspace));
            let mut search = ui.ctx().data(|d| d.get_temp::<String>(id).unwrap_or_default());
            super::foundation_page(ui, state, actions, &mut search);
            ui.ctx().data_mut(|d| d.insert_temp(id, search));
            return;
        }
        if state.board == "experiments" {
            super::experiments_page(ui, state, actions);
            return;
        }
        if state.board == "nucleus" {
            ScrollArea::vertical().id_salt("nucleus-ring").show(ui, |ui| {
                super::ring::draw(ui, &state.nucleus.seats);
            });
            return;
        }
        if state.board == "easel" {
            ScrollArea::vertical().id_salt("easel-page").show(ui, |ui| {
                super::easel::page(ui, &state.workspace);
            });
            return;
        }
        let mesh_face = state
            .board
            .strip_prefix("mesh ")
            .filter(|face| *face == "hud" || crate::ide::mesh::is_zone(face))
            .map(str::to_string);
        if let Some(face) = mesh_face {
            let organs = crate::ide::mesh::organs(std::path::Path::new(&state.workspace));
            if let Some(id) = super::body::draw(ui, &organs, &face, &state.nucleus.seats) {
                show_mesh(state, &id);
            }
            return;
        }
        ScrollArea::vertical().id_salt(("board", &state.board)).show(ui, |ui| {
            if state.board == "mesh middle" {
                super::desk_records::ledger(ui, &state.workspace);
                ui.separator();
                ui.collapsing("Middle · catalog and last page read", |ui| {
                    ui.label(RichText::new(&state.board_text).monospace());
                });
            } else {
                ui.label(RichText::new(&state.board_text).monospace());
            }
        });
        return;
    }
    if state.buffers.is_empty() {
        welcome(ui, state);
        return;
    }

    // The open files, one tab each.
    let mut show = None;
    let mut close = None;
    ui.horizontal_wrapped(|ui| {
        for (n, buffer) in state.buffers.iter().enumerate() {
            let name = if buffer.dirty() {
                format!("• {}", buffer.name())
            } else {
                buffer.name().to_string()
            };
            if ui
                .selectable_label(state.current == Some(n), name)
                .on_hover_text(&buffer.path)
                .clicked()
            {
                show = Some(n);
            }
            if ui
                .small_button("×")
                .on_hover_text("Close this file")
                .clicked()
            {
                close = Some(n);
            }
            ui.add_space(6.0);
        }
    });
    if let Some(n) = show {
        state.current = Some(n);
        state.die_step = n + 1;
    }
    if let Some(n) = close {
        state.want_close(n);
    }
    ui.separator();

    // Closing a file with changes is asked about, never done silently.
    if let Some(n) = state.closing {
        let name = state.buffers.get(n).map(|b| b.name().to_string());
        if let Some(name) = name {
            let mut save_first = false;
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("{name} has changes that are not saved."),
                );
                if ui.button("Save").clicked() {
                    save_first = true;
                }
                if ui.button("Close without saving").clicked() {
                    state.close(n);
                }
                if ui.button("Keep it open").clicked() {
                    state.closing = None;
                }
            });
            if save_first {
                state.closing = None;
                actions.push(Action::Save(n));
            }
            ui.separator();
        } else {
            state.closing = None;
        }
    }

    let Some(n) = state.current.filter(|n| *n < state.buffers.len()) else {
        return;
    };
    if let Some(notice) = state.buffers[n].notice.clone() {
        let changed_on_disk = state.buffers[n].changed_on_disk;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(ui.visuals().warn_fg_color, notice);
            if changed_on_disk {
                if ui
                    .button("read it again from disk")
                    .on_hover_text(
                        "Shows the file as it is on disk now. What you typed here is dropped.",
                    )
                    .clicked()
                {
                    actions.extend(state.read_again(n));
                }
                if ui
                    .button("save mine over it")
                    .on_hover_text(
                        "Writes what is in the editor. What the other program wrote is lost.",
                    )
                    .clicked()
                {
                    actions.extend(state.write_over(n));
                }
            }
        });
        ui.separator();
    }
    state.cursor = code(ui, &mut state.buffers[n]);
}

/// The text of a file, with line numbers and colours. Returns where the
/// cursor is: line and column, from 1.
fn code(ui: &mut egui::Ui, buffer: &mut Buffer) -> Option<(usize, usize)> {
    let language = buffer.language();
    let theme = egui_extras::syntax_highlighting::CodeTheme::from_style(ui.style());
    let mut layouter = |ui: &egui::Ui, text: &str, _wrap_width: f32| {
        let mut job = egui_extras::syntax_highlighting::highlight(
            ui.ctx(),
            ui.style(),
            &theme,
            text,
            language,
        );
        // Code is not wrapped: a long line is scrolled to.
        job.wrap.max_width = f32::INFINITY;
        ui.fonts(|fonts| fonts.layout_job(job))
    };

    let lines = buffer.text.bytes().filter(|b| *b == b'\n').count() + 1;
    let numbers = line_numbers(ui.ctx(), lines);
    let row = ui.text_style_height(&egui::TextStyle::Monospace);
    let rows = ((ui.available_height() / row) as usize).max(4);
    let visible = ui.available_width();

    let mut cursor = None;
    ScrollArea::both()
        .id_salt(("ide_code", &buffer.path))
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let gutter = ui
                    .vertical(|ui| {
                        // The editor's text starts two points down.
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(RichText::new(&*numbers).monospace().weak())
                                .selectable(false)
                                .extend(),
                        );
                    })
                    .response
                    .rect
                    .width();
                let shown = TextEdit::multiline(&mut buffer.text)
                    .id_salt(("ide_text", &buffer.path))
                    .code_editor()
                    .frame(false)
                    .desired_width((visible - gutter - 24.0).max(100.0))
                    .desired_rows(rows)
                    .layouter(&mut layouter)
                    .show(ui);
                cursor = shown.cursor_range.map(|range| {
                    let at = range.primary.pcursor;
                    (at.paragraph + 1, at.offset + 1)
                });
            });
        });
    cursor
}

/// `1\n2\n3…`, right-aligned, kept from frame to frame while the number
/// of lines stays the same.
fn line_numbers(ctx: &egui::Context, lines: usize) -> Arc<str> {
    let id = egui::Id::new("ide_line_numbers");
    if let Some((kept_for, kept)) = ctx.data(|d| d.get_temp::<(usize, Arc<str>)>(id))
        && kept_for == lines
    {
        return kept;
    }
    let width = lines.to_string().len();
    let mut numbers = String::with_capacity(lines * (width + 1));
    for n in 1..=lines {
        let _ = writeln!(numbers, "{n:>width$}");
    }
    numbers.pop();
    let numbers: Arc<str> = numbers.into();
    ctx.data_mut(|d| d.insert_temp(id, (lines, Arc::clone(&numbers))));
    numbers
}

fn welcome(ui: &mut egui::Ui, state: &State) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.set_max_width(640.0);
        ui.heading("Lower Willis");
        ui.add_space(8.0);
        ui.label(
            "The app on this gate. The center is the editor. The left side is the folder. \
             Gaia sits on the right and asks the models on this device. The one-dot die \
             is the free space: click it to walk the open files.",
        );
        ui.add_space(12.0);
        ui.label("Pick a file on the left. Ctrl+S saves it.");
        ui.add_space(8.0);
        if state.nucleus.seats.is_empty() {
            let line = state.nucleus.line();
            if !line.is_empty() {
                ui.label(RichText::new(line).monospace());
            }
        } else {
            ui.label(RichText::new("Nucleus on this gate").strong());
            ui.add_space(4.0);
            for seat in &state.nucleus.seats {
                let mark = if seat.here { "here" } else { "absent" };
                ui.label(
                    RichText::new(format!("{:<8} {:<12} {mark}", seat.layer, seat.primal))
                        .monospace(),
                );
            }
        }
    });
}

// ──────────────────────────────── the chat ───────────────────────────────

/// What was clicked in the conversation; applied once it is no longer
/// being read.
enum Click {
    Answer { id: u64, allow: bool, always: bool },
    Apply(usize),
}

fn chat_panel(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    ui.set_max_width(ui.available_width());
    egui::TopBottomPanel::top("ide_chat_top")
        .show_separator_line(true)
        .show_inside(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Build").strong())
                    .on_hover_text("The agent that speaks. It plans, reads, and proposes. You accept each change.");
                if state.models.is_empty() {
                    ui.weak("no model that can use tools");
                } else {
                    let shown = format!("{} Nucleus", state.model);
                    egui::ComboBox::from_id_salt("ide_model")
                        .selected_text(shown)
                        .width(168.0)
                        .show_ui(ui, |ui| {
                            for model in &state.models {
                                ui.selectable_value(
                                    &mut state.model,
                                    model.name.clone(),
                                    &model.name,
                                );
                            }
                        });
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("worker").strong());
                if state.models.is_empty() {
                    ui.weak("same");
                } else {
                    let shown = if state.worker.is_empty() {
                        "same"
                    } else {
                        state.worker.as_str()
                    };
                    egui::ComboBox::from_id_salt("ide_worker")
                        .selected_text(shown)
                        .width(168.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut state.worker, String::new(), "same");
                            for model in &state.models {
                                ui.selectable_value(
                                    &mut state.worker,
                                    model.name.clone(),
                                    &model.name,
                                );
                            }
                        })
                        .response
                        .on_hover_text(
                            "A second model for a subtask. Same means the over-agent works alone. \
                             Grok and ChatGPT can also send a chain to POST /api/cross on this device.",
                        );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !state.running && !state.chat.is_empty(),
                            egui::Button::new("clear").small(),
                        )
                        .on_hover_text("Forget this conversation and start a new one")
                        .clicked()
                    {
                        actions.extend(state.clear_chat());
                    }
                });
            });
            ui.add_space(4.0);
        });

    egui::TopBottomPanel::bottom("ide_chat_bottom")
        .show_separator_line(true)
        .show_inside(ui, |ui| chat_input(ui, state, actions));

    let mut clicks = Vec::new();
    egui::CentralPanel::default().show_inside(ui, |ui| {
        ScrollArea::vertical()
            .id_salt("ide_chat_scroll")
            .auto_shrink(false)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if state.chat.is_empty() {
                    ui.add_space(48.0);
                    ui.vertical_centered(|ui| {
                        ui.heading("Ask anything");
                        ui.add_space(8.0);
                        let model = if state.model.is_empty() {
                            "no model yet".to_string()
                        } else {
                            format!("Build · {} Nucleus", state.model)
                        };
                        ui.label(RichText::new(model).color(Color32::from_rgb(125, 211, 252)));
                        ui.add_space(4.0);
                        ui.label(RichText::new(mcp_mark(state)).small().weak())
                            .on_hover_text(mcp_about(state));
                    });
                    ui.add_space(16.0);
                    ui.weak(
                        "She reads and searches this folder herself. A change she proposes \
                         is not in the file until you apply it and save. She asks before \
                         running any command.",
                    );
                }
                for held in &state.pictures {
                    show_picture(ui, held);
                    ui.add_space(6.0);
                }
                for (n, item) in state.chat.iter().enumerate() {
                    chat_item(ui, n, item, &mut clicks);
                    ui.add_space(6.0);
                }
                if state.running {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.weak("Gaia is working…");
                    });
                }
            });
    });
    for click in clicks {
        match click {
            Click::Answer { id, allow, always } => {
                actions.extend(state.answer(id, allow, always));
            }
            Click::Apply(n) => actions.extend(state.apply_proposal(n)),
        }
    }
}

fn chat_input(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    ui.add_space(6.0);
    let mut remove = None;
    for (n, held) in state.attached.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.weak(&held.path);
            if ui.small_button("remove").clicked() {
                remove = Some(n);
            }
        });
        show_picture(ui, held);
    }
    if let Some(n) = remove {
        state.attached.remove(n);
    }
    let input = egui::Id::new("ide_chat_input");
    let focused = ui.memory(|m| m.has_focus(input));
    let by_key = focused && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
    ui.add(
        TextEdit::multiline(&mut state.input)
            .id(input)
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .hint_text("Ask anything… Ctrl+Enter sends, Ctrl+V pastes a screenshot"),
    );
    ui.horizontal_wrapped(|ui| {
        if state.running {
            if ui.button("stop").clicked() {
                actions.extend(state.stop());
            }
        } else {
            let can_ask = (!state.input.trim().is_empty() || !state.attached.is_empty())
                && !state.model.is_empty();
            if ui.add_enabled(can_ask, egui::Button::new("ask")).clicked() || (by_key && can_ask) {
                actions.extend(state.ask());
            }
        }
        ui.checkbox(&mut state.share_file, "open file")
            .on_hover_text("Tell Gaia which file is open in the editor.");
        if state.can_primals {
            ui.checkbox(&mut state.use_primals, "primals")
                .on_hover_text(
                    "Let Gaia list the primals running on this device and call their methods. \
                 She asks before every single call. Leave it off for ordinary code work: \
                 a small model works better with fewer tools.",
                );
        }
        if state.can_cursor {
            ui.checkbox(&mut state.use_cursor, "cursor (cloud)")
                .on_hover_text(
                    "Let Gaia ask Cursor's cloud agent. That sends the question, and whatever \
                 its agent reads in this folder, off this device. She asks before every \
                 single question. Off again each time the window opens.",
                );
        }
    });
    ui.add_space(4.0);
}

fn show_picture(ui: &mut egui::Ui, held: &Picture) {
    let id = egui::Id::new(("paste", &held.path));
    let texture = ui.ctx().data(|data| data.get_temp::<egui::TextureHandle>(id));
    let texture = texture.unwrap_or_else(|| {
        let image = egui::ColorImage::from_rgba_unmultiplied([held.width, held.height], &held.rgba);
        let texture = ui.ctx().load_texture(
            &held.path,
            image,
            egui::TextureOptions::LINEAR,
        );
        ui.ctx().data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    });
    let width = ui.available_width().min(360.0);
    let height = (width * held.height as f32 / held.width.max(1) as f32).min(240.0);
    ui.image((texture.id(), egui::vec2(width, height)));
    ui.horizontal(|ui| {
        ui.weak(&held.path);
        if ui.small_button("copy").on_hover_text("Put this image back on the clipboard").clicked()
        {
            let _ = copy_picture(held);
        }
    });
}

fn copy_picture(held: &Picture) -> bool {
    let Ok(mut board) = arboard::Clipboard::new() else {
        return false;
    };
    board
        .set_image(arboard::ImageData {
            width: held.width,
            height: held.height,
            bytes: std::borrow::Cow::Borrowed(&held.rgba),
        })
        .is_ok()
}

fn chat_item(ui: &mut egui::Ui, n: usize, item: &Item, clicks: &mut Vec<Click>) {
    match item {
        Item::User(text) => {
            egui::Frame::none()
                .fill(ui.visuals().faint_bg_color)
                .rounding(4.0)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(text);
                });
        }
        Item::Gaia(text) => prose(ui, text),
        Item::Step(step) => step_row(ui, step, clicks),
        Item::Proposal(proposal) => proposal_box(ui, n, proposal, clicks),
        Item::Note(text) => {
            ui.label(RichText::new(text).small().weak());
        }
        Item::Facts(text) => {
            ui.label(RichText::new(text).small());
        }
        Item::Error(text) => {
            ui.colored_label(ui.visuals().error_fg_color, text);
        }
    }
}

/// What Gaia wrote: prose as prose, fenced code as code.
fn prose(ui: &mut egui::Ui, text: &str) {
    for (is_code, part) in fenced(text) {
        if part.trim().is_empty() {
            continue;
        }
        if is_code {
            egui::Frame::none()
                .fill(ui.visuals().code_bg_color)
                .rounding(3.0)
                .inner_margin(5.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(part.trim_end()).monospace());
                });
        } else {
            ui.label(part.trim());
        }
    }
}

/// Split text at its ``` fences: `(is it code, the part)`. A fence left
/// open (Gaia is still writing) counts as code to the end.
pub fn fenced(text: &str) -> Vec<(bool, String)> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut in_code = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            parts.push((in_code, std::mem::take(&mut part)));
            in_code = !in_code;
        } else {
            part.push_str(line);
        }
    }
    parts.push((in_code, part));
    parts.retain(|(_, part)| !part.is_empty());
    parts
}

fn step_row(ui: &mut egui::Ui, step: &Step, clicks: &mut Vec<Click>) {
    let is_command = step.name == "run_command";
    let (mark, colour) = match step.state {
        StepState::Running => ("…", ui.visuals().weak_text_color()),
        StepState::Asking => ("?", ui.visuals().warn_fg_color),
        StepState::Done(true) => ("✔", green(ui)),
        StepState::Done(false) => ("✖", ui.visuals().error_fg_color),
    };
    ui.horizontal_top(|ui| {
        ui.label(RichText::new(mark).color(colour).monospace());
        let what = if is_command {
            format!("$ {}", step.summary)
        } else {
            step.summary.clone()
        };
        ui.add(egui::Label::new(fixed(what)).wrap());
    });

    if step.state == StepState::Asking {
        if let Some(warn) = &step.warn {
            ui.colored_label(ui.visuals().warn_fg_color, warn);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(match step.name.as_str() {
                "run_command" => "Gaia wants to run this command.",
                "primal_call" => "Gaia wants to call this method on this primal.",
                "ask_cursor" => "Gaia wants to ask Cursor's cloud agent.",
                _ => "Gaia wants to do this.",
            });
            let (yes, no) = if is_command {
                ("run it", "don't run")
            } else if step.once {
                ("allow this once", "don't allow")
            } else {
                ("allow", "don't allow")
            };
            let id = step.id;
            if ui.button(yes).clicked() {
                clicks.push(Click::Answer {
                    id,
                    allow: true,
                    always: false,
                });
            }
            if ui.button(no).clicked() {
                clicks.push(Click::Answer {
                    id,
                    allow: false,
                    always: false,
                });
            }
            if step.once {
                ui.weak("Asked every time.");
            } else if ui
                .button("run every command in this chat")
                .on_hover_text(
                    "Gaia will run any command she chooses without asking, until you \
                     press clear or close the window.",
                )
                .clicked()
            {
                clicks.push(Click::Answer {
                    id,
                    allow: true,
                    always: true,
                });
            }
        });
    }

    if let Some(result) = step.result.as_deref().filter(|r| !r.trim().is_empty()) {
        egui::CollapsingHeader::new(RichText::new("what came back").small().weak())
            .id_salt(("ide_step", step.id))
            .show(ui, |ui| {
                let (shown, cut) = clipped(result, RESULT_CHARS);
                ui.label(fixed(shown));
                if cut {
                    ui.weak("… (the rest is not shown here; Gaia got all of it)");
                }
            });
    }
}

/// How many spaces every line that is not blank starts with.
fn shared_indent<'a>(lines: impl Iterator<Item = &'a str>) -> usize {
    lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start_matches(' ').len())
        .min()
        .unwrap_or(0)
}

/// The first `most` characters of `text`, and whether anything was left off.
fn clipped(text: &str, most: usize) -> (&str, bool) {
    match text.char_indices().nth(most) {
        Some((at, _)) => (&text[..at], true),
        None => (text, false),
    }
}

fn proposal_box(ui: &mut egui::Ui, n: usize, proposal: &Proposal, clicks: &mut Vec<Click>) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let (title, removed, added) = match &proposal.change {
            Change::Replace { old, fresh } => ("change to", old.as_str(), fresh.as_str()),
            Change::Whole(content) => ("new file", "", content.as_str()),
        };
        ui.label(RichText::new(format!("{title} {}", short_name(&proposal.file))).strong())
            .on_hover_text(&proposal.file);

        let red = ui.visuals().error_fg_color;
        let green = green(ui);
        // The panel is narrow: what every line is indented by is left off.
        let indent = shared_indent(removed.lines().chain(added.lines()));
        let mut shown = 0;
        let mut left_off = 0;
        for (sign, colour, text) in [("-", red, removed), ("+", green, added)] {
            for line in text.lines() {
                if shown < DIFF_LINES {
                    let line = line.get(indent..).unwrap_or("");
                    ui.label(fixed(format!("{sign} {line}")).color(colour));
                    shown += 1;
                } else {
                    left_off += 1;
                }
            }
        }
        if left_off > 0 {
            ui.weak(format!(
                "… {left_off} more lines; all of it shows in the editor once applied"
            ));
        }

        match &proposal.applied {
            None => {
                if ui
                    .button("apply to the editor")
                    .on_hover_text("Puts the change into the editor. Nothing is written to disk until you save.")
                    .clicked()
                {
                    clicks.push(Click::Apply(n));
                }
            }
            Some(Ok(())) => {
                ui.label(
                    RichText::new("In the editor. Not on disk until you save (Ctrl+S).")
                        .small()
                        .color(green),
                );
            }
            Some(Err(why)) => {
                ui.colored_label(red, why);
                if ui.button("try again").clicked() {
                    clicks.push(Click::Apply(n));
                }
            }
        }
    });
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
