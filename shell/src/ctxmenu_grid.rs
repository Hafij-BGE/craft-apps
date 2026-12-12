use super::*;
// ───────────────────────────── Sheet ─────────────────────────────

/// Before a Sheet tab's pass: GridCraft leaves its cell menu to the suite.
pub fn grid_before(app: &mut gridcraft_ui_egui::SheetApp) {
    app.chrome.own_cell_menu = true;
}

/// After a Sheet tab's pass: the suite's cell menu where GridCraft was asked for its own.
pub fn grid_after(m: &mut WordMenus, app: &mut gridcraft_ui_egui::SheetApp, ctx: &egui::Context) {
    if let Some(at) = app.grid.context_menu.take() {
        m.menu = Some(Menu { at, born: ctx.cumulative_frame_nr(), rect: None, sub: None, sub_rect: None, hot: None, rects: Vec::new() });
    }
    if m.menu.is_none() {
        return;
    }
    let mut list: Vec<Row> = gridcraft_ui_egui::grid::suite_cell_items(app)
        .into_iter()
        .map(|(label, id)| if label == "-" { Row::rule() } else { grid_row(ctx, label, id) })
        .collect();
    ai_rows(ctx, &mut list);
    let Some(Some(act)) = show_list(m, &list, ctx) else { return };
    match act {
        Act::Grid(id) => gridcraft_ui_egui::grid::suite_cell_pick(app, ctx, id),
        Act::Ai(i) => {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(AI_ASK), i));
        }
        _ => {}
    }
    ctx.request_repaint();
}

fn grid_row(ctx: &egui::Context, label: &str, id: &'static str) -> Row {
    let icon = match id {
        "edit.cut" => Ic::Cut,
        "edit.copy" => Ic::Copy,
        "edit.paste" => Ic::Paste,
        "ui:pasteSpecial" => Ic::PasteSpecial,
        "ui:pasteData" => Ic::PasteText,
        "ui:insertCells" | "ui:insertPaste" => Ic::TInsert,
        "ui:deleteCells" => Ic::TDelete,
        "edit.clearContents" | "edit.clearHyperlinks" => Ic::Ignore,
        "ui:filterValue" => Ic::Distribute,
        "data.sortAscending" | "data.sortDescending" => Ic::Direction,
        "pivot.showDetails" => Ic::Summary,
        "ui:newComment" | "ui:newNote" => Ic::Comment,
        "ui:formatCells" => Ic::Props,
        "ui:pickList" => Ic::Toc,
        "ui:defineName" => Ic::Field,
        "ui:insertLink" | "ui:openLink" => Ic::Link,
        _ => Ic::None,
    };
    let mut row = Row::plain(label, icon, Act::Grid(id));
    // Commands show their shortcut and state; the dialogs (`ui:`) are always there.
    if !id.starts_with("ui:") {
        let r = craft::ui::runtime::commands::resolve(ctx, craft::keymap::CommandRef::new(id));
        row.keys = r.chord_text.as_deref().unwrap_or("").to_string();
    }
    row
}

