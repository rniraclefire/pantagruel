use super::Explorer;
use crate::{
    editor::{DraggedInstances, Outbox, Session, commands::Command},
    place::Place,
};

const HOVER_EXPAND_DELAY: f64 = 0.6;
const AUTOSCROLL_MARGIN: f32 = 24.0;
const AUTOSCROLL_SPEED: f32 = 600.0;

pub(super) fn selection(session: &Session, id: ree::InstanceId) -> Vec<ree::InstanceId> {
    let place = &session.place;
    let mut ids = if session.selection.contains(&id) {
        session.selection.clone()
    } else {
        vec![id]
    };
    ids.retain(|&id| place.can_reparent(id));
    let all = ids.clone();
    ids.retain(|&id| !all.iter().any(|&other| place.is_descendant_of(id, other)));
    ids
}

fn can_drop(place: &Place, dragged: &[ree::InstanceId], target: ree::InstanceId) -> bool {
    !dragged
        .iter()
        .any(|&id| id == target || place.is_descendant_of(target, id))
}

impl Explorer {
    pub(super) fn drop_target(
        &mut self,
        ui: &egui::Ui,
        place: &Place,
        outbox: &mut Outbox,
        target: ree::InstanceId,
        response: &egui::Response,
    ) -> Option<ree::InstanceId> {
        if let Some(dragged) = response.dnd_release_payload::<DraggedInstances>()
            && can_drop(place, &dragged.0, target)
        {
            outbox.command(Command::Reparent {
                ids: dragged.0.clone(),
                parent: target,
            });
            self.expanded.insert(target);
            return None;
        }

        let dragged = response.dnd_hover_payload::<DraggedInstances>()?;
        if !can_drop(place, &dragged.0, target) {
            return None;
        }
        ui.painter().rect_stroke(
            response.rect,
            ui.visuals().widgets.active.corner_radius,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Inside,
        );
        Some(target)
    }

    pub(super) fn hover_expand(&mut self, ui: &egui::Ui, hovered: Option<ree::InstanceId>) {
        let Some(id) = hovered else {
            self.drop_hover = None;
            return;
        };
        let now = ui.input(|i| i.time);
        match self.drop_hover {
            Some((hovering, since)) if hovering == id => {
                let waited = now - since;
                if waited >= HOVER_EXPAND_DELAY {
                    self.expanded.insert(id);
                    self.drop_hover = None;
                } else {
                    let remaining = std::time::Duration::from_secs_f64(HOVER_EXPAND_DELAY - waited);
                    ui.ctx().request_repaint_after(remaining);
                }
            }
            _ => self.drop_hover = Some((id, now)),
        }
    }
}

pub(super) fn autoscroll(ui: &egui::Ui) {
    if !egui::DragAndDrop::has_payload_of_type::<DraggedInstances>(ui.ctx()) {
        return;
    }
    let Some(pointer) = ui.ctx().pointer_hover_pos() else {
        return;
    };
    let clip = ui.clip_rect();
    if !clip.x_range().contains(pointer.x) {
        return;
    }

    let step = AUTOSCROLL_SPEED * ui.input(|i| i.stable_dt);
    let delta = if (clip.top()..clip.top() + AUTOSCROLL_MARGIN).contains(&pointer.y) {
        step
    } else if (clip.bottom() - AUTOSCROLL_MARGIN..clip.bottom()).contains(&pointer.y) {
        -step
    } else {
        return;
    };
    ui.scroll_with_delta(egui::vec2(0.0, delta));
    ui.ctx().request_repaint();
}

pub(super) fn label(ctx: &egui::Context, place: &Place) {
    let Some(dragged) = egui::DragAndDrop::payload::<DraggedInstances>(ctx) else {
        return;
    };
    let Some(pointer) = ctx.pointer_latest_pos() else {
        return;
    };
    let text = match dragged.0.as_slice() {
        [id] => place.name(*id),
        ids => format!("{} instances", ids.len()),
    };
    egui::Area::new(egui::Id::new("explorer_drag_label"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(pointer + egui::vec2(14.0, 6.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(text));
        });
}
