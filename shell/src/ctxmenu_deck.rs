use super::*;
// ───────────────────────────── Slide ─────────────────────────────

/// Before a Slide tab's pass: DeckCraft leaves its canvas menu to the suite.
pub fn deck_before(app: &mut deckcraft_ui_egui::SlideApp) {
    app.own_canvas_menu = true;
}

/// After a Slide tab's pass: opens the suite's menu where DeckCraft was asked for its own, and
/// draws it.
pub fn deck_after(m: &mut WordMenus, app: &mut deckcraft_ui_egui::SlideApp, ctx: &egui::Context) {
    if let Some(at) = app.own_menu_at.take() {
        m.menu = Some(Menu { at, born: ctx.cumulative_frame_nr(), rect: None, sub: None, sub_rect: None, hot: None, rects: Vec::new() });
    }
    if m.menu.is_none() {
        return;
    }
    let list = deck_rows(app, ctx);
    let Some(out) = show_list(m, &list, ctx) else { return };
    app.squiggles.menu_word = None;
    let Some(act) = out else { return };
    match act {
        Act::Cmd(id, params) => {
            let _ = app.run(id, params);
        }
        Act::Dialog(id, params) => app.open_dialog(id, params),
        Act::Ignore(w) => app.squiggles.ignore(&w),
        Act::Guide(vertical) => {
            let _ = app.run("guide.add", json!({"vertical": vertical}));
            let _ = app.run("view.guides", json!({"on": true}));
        }
        Act::Ai(i) => {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(AI_ASK), i));
        }
        _ => {}
    }
    ctx.request_repaint();
}

fn deck_rows(app: &deckcraft_ui_egui::SlideApp, ctx: &egui::Context) -> Vec<Row> {
    use deckcraft_engine::cmd::points;
    use deckcraft_engine::model::ShapeKind;
    use deckcraft_ui_egui::squiggles::Tag;
    let mut out = Vec::new();
    let st = app.session.active();
    let tool = &app.session.tool;
    // Edit Points: the point or segment under the pointer, then Exit Edit Points.
    if let Some(shape) = st.and_then(|st| tool.editing_points(st).and_then(|id| st.shape(id).cloned())) {
        if let Some((path, index)) = tool.edit_segment {
            let current = points::segment_kind_of(&shape, path, index);
            for (label, kind) in [("Straight Segment", "straight"), ("Curved Segment", "curved")] {
                out.push(Row { checked: current == Some(kind), ..cmd(ctx, label, "shape.segmentType", json!({"path": path, "segment": index, "type": kind}), Ic::None) });
            }
            let t = tool.edit_segment_t.unwrap_or(0.5);
            out.push(cmd(ctx, "Add Point", "shape.addPoint", json!({"path": path, "segment": index, "t": t}), Ic::TInsert));
            let closed = points::closed_at(&shape, path, index);
            out.push(Row { enabled: closed == Some(true), ..cmd(ctx, "Delete Segment", "shape.deleteSegment", json!({"path": path, "segment": index}), Ic::TDelete) });
            let (label, id, at) = match closed {
                Some(false) => ("Close Path", "shape.closePath", index),
                _ => ("Open Path", "shape.openPath", points::segment_start_of(&shape, path, index).unwrap_or(index)),
            };
            out.push(cmd(ctx, label, id, json!({"path": path, "index": at}), Ic::Shape));
            out.push(Row::rule());
        } else if let Some((path, index)) = tool.edit_vertex {
            let current = points::kind_of(&shape, path, index);
            for (label, kind) in [("Smooth Point", "smooth"), ("Straight Point", "straight"), ("Corner Point", "corner")] {
                out.push(Row { checked: current == Some(kind), ..cmd(ctx, label, "shape.pointType", json!({"path": path, "index": index, "type": kind}), Ic::None) });
            }
            out.push(cmd(ctx, "Delete Point", "shape.deletePoint", json!({"path": path, "index": index}), Ic::TDelete));
            let (label, id) = match points::closed_at(&shape, path, index) {
                Some(false) => ("Close Path", "shape.closePath"),
                _ => ("Open Path", "shape.openPath"),
            };
            out.push(cmd(ctx, label, id, json!({"path": path, "index": index}), Ic::Shape));
            out.push(Row::rule());
        }
        out.push(cmd(ctx, "Exit Edit Points", "shape.editPoints", json!({"on": false}), Ic::Ignore));
        return out;
    }
    // A misspelt word: its corrections, Ignore All, Add to Dictionary.
    if let Some(word) = app.squiggles.menu_word.clone() {
        let params = |start: usize, cut: &str, to: &str| match word.tag {
            Tag::Shape { id, para } => json!({"shape": id, "para": para, "start": start, "word": cut, "to": to}),
            Tag::Cell { id, row, col, para } => json!({"shape": id, "row": row, "col": col, "para": para, "start": start, "word": cut, "to": to}),
            Tag::Notes { .. } => json!({}),
        };
        out.push(Row::heading("Possible spelling mistake"));
        if let Some(from) = word.delete_from {
            let gap = st
                .and_then(|st| match word.tag {
                    Tag::Shape { id, para } => st.shape(id)?.text.as_ref()?.paragraphs.get(para).map(|p| p.text()),
                    Tag::Cell { id, row, col, para } => match &st.shape(id)?.kind {
                        ShapeKind::Table(table) => table.cell(row, col)?.text.paragraphs.get(para).map(|p| p.text()),
                        _ => None,
                    },
                    Tag::Notes { .. } => None,
                })
                .map(|text| text.chars().skip(from).take(word.start - from).collect::<String>())
                .unwrap_or_else(|| " ".repeat(word.start - from));
            let cut = format!("{gap}{}", word.word);
            out.push(cmd(ctx, "Delete Repeated Word", "review.spellingChange", params(from, &cut, ""), Ic::TDelete));
        } else if word.suggestions.is_empty() {
            out.push(Row::heading("(no spelling suggestions)"));
        }
        for sgt in &word.suggestions {
            out.push(cmd(ctx, sgt, "review.spellingChange", params(word.start, &word.word, sgt), Ic::Spell));
        }
        out.push(Row::plain("Ignore All", Ic::Ignore, Act::Ignore(word.word.clone())));
        out.push(cmd(ctx, "Add to Dictionary", "review.addToDictionary", json!({"word": word.word}), Ic::Dict));
        out.push(Row::rule());
    }
    out.push(cmd(ctx, "Cut", "edit.cut", json!({}), Ic::Cut));
    out.push(cmd(ctx, "Copy", "edit.copy", json!({}), Ic::Copy));
    out.push(cmd(ctx, "Paste", "edit.paste", json!({}), Ic::Paste));
    out.push(Row::rule());
    let editing = st.is_some_and(|st| st.selection.text.as_ref().is_some_and(|text| !text.notes));
    let shapes = st.is_some_and(|st| !st.selection.shapes.is_empty());
    if editing {
        out.push(cmd(ctx, "Paragraph…", "format.paragraphDialog", json!({}), Ic::Para));
        out.push(cmd(ctx, "Bullets", "format.bullets", json!({}), Ic::Distribute));
        out.push(cmd(ctx, "Numbering", "format.numbering", json!({}), Ic::Toc));
        out.push(Row::plain("Link…", Ic::Link, Act::Dialog("hyperlink", json!({}))));
        out.push(Row::rule());
        out.push(cmd(ctx, "Format Shape…", "view.pane", json!({"pane": "format"}), Ic::Shape));
    } else if shapes {
        out.push(cmd(ctx, "Edit Text", "text.edit", json!({}), Ic::Improve));
        if st.is_some_and(|st| st.selection.shapes.len() == 1 && st.selected_shapes().iter().all(|shape| !shape.is_line())) {
            out.push(cmd(ctx, "Edit Points", "shape.editPoints", json!({"on": true}), Ic::Shape));
        }
        out.push(cmd(ctx, "Font…", "format.fontDialog", json!({}), Ic::Font));
        out.push(cmd(ctx, "Paragraph…", "format.paragraphDialog", json!({}), Ic::Para));
        for (label, rows) in [
            ("Bring to Front", [("Bring to Front", "arrange.bringToFront"), ("Bring Forward", "arrange.bringForward")]),
            ("Send to Back", [("Send to Back", "arrange.sendToBack"), ("Send Backward", "arrange.sendBackward")]),
            ("Group", [("Group", "arrange.group"), ("Ungroup", "arrange.ungroup")]),
        ] {
            let sub = rows.iter().map(|(l, id)| cmd(ctx, l, id, json!({}), Ic::Wrap)).collect();
            out.push(Row::submenu(label, Ic::Wrap, sub));
        }
        let locked = st.is_some_and(|st| st.selected_shapes().iter().all(|shape| shape.locked));
        out.push(cmd(ctx, if locked { "Unlock" } else { "Lock" }, "shape.lock", json!({"locked": !locked}), Ic::Props));
        if st.is_some_and(|st| st.selected_shapes().iter().any(|shape| matches!(shape.kind, ShapeKind::Picture { .. }))) {
            out.push(cmd(ctx, "Change Picture…", "app.changePictureDialog", json!({}), Ic::Picture));
        }
        out.push(Row::plain("Link…", Ic::Link, Act::Dialog("hyperlink", json!({}))));
        out.push(Row::plain("Edit Alt Text…", Ic::Alt, Act::Dialog("altText", json!({}))));
        out.push(cmd(ctx, "Set as Default Shape", "shape.setDefault", json!({}), Ic::Shape));
        out.push(cmd(ctx, "Size and Position…", "shape.sizePosition", json!({}), Ic::Crop));
        out.push(cmd(ctx, "Format Shape…", "view.pane", json!({"pane": "format"}), Ic::Shape));
    } else {
        let layouts: Vec<Row> = st
            .and_then(|st| st.doc.masters.first().map(|master| master.layouts.iter().map(|layout| cmd(ctx, &layout.name, "slide.layout", json!({"layout": layout.id.0}), Ic::Toc)).collect()))
            .unwrap_or_default();
        out.push(Row::submenu("Layout", Ic::Toc, layouts));
        out.push(Row::submenu(
            "Grid and Guides",
            Ic::Distribute,
            vec![
                Row { checked: app.ui.guides, ..cmd(ctx, "Guides", "view.guides", json!({"on": !app.ui.guides}), Ic::None) },
                Row::plain("Add Vertical Guide", Ic::TInsert, Act::Guide(true)),
                Row::plain("Add Horizontal Guide", Ic::TInsert, Act::Guide(false)),
            ],
        ));
        out.push(cmd(ctx, "Reset Slide", "slide.reset", json!({}), Ic::Ignore));
        out.push(cmd(ctx, "Format Background…", "view.pane", json!({"pane": "background"}), Ic::Picture));
        out.push(Row::plain("New Comment", Ic::Comment, Act::Dialog("comment", json!({}))));
    }
    if editing || shapes {
        ai_rows(ctx, &mut out);
    }
    out
}

