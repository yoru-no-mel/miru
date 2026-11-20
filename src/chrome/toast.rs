use std::time::{Duration, Instant};

use crate::theme;

/// Small, non-interactive status/error notification matching the menu chrome.
pub struct StatusToast {
    message: String,
    created: Instant,
    error: bool,
}

impl StatusToast {
    pub fn new(message: impl Into<String>, error: bool) -> Self {
        Self {
            message: message.into(),
            created: Instant::now(),
            error,
        }
    }

    pub fn show(&self, ctx: &egui::Context, now: Instant) {
        if now.saturating_duration_since(self.created) >= Duration::from_secs(5) {
            return;
        }
        let width = (ctx.screen_rect().width() - 32.0).clamp(48.0, 480.0);
        egui::Area::new(egui::Id::new("status-toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -86.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                super::menu_frame()
                    .inner_margin(egui::Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_max_width(width - 24.0);
                        ui.style_mut().interaction.selectable_labels = false;
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.horizontal_top(|ui| {
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(14.0, 16.0),
                                egui::Sense::hover(),
                            );
                            let center = rect.center();
                            let color = if self.error { theme::ACCENT } else { theme::TEXT_DIM };
                            let stroke = egui::Stroke::new(1.3_f32, color);
                            let painter = ui.painter();
                            painter.circle_stroke(center, 6.0, stroke);
                            if self.error {
                                painter.line_segment(
                                    [center + egui::vec2(0.0, -3.0), center + egui::vec2(0.0, 0.5)],
                                    stroke,
                                );
                                painter.circle_filled(center + egui::vec2(0.0, 3.0), 0.8, color);
                            } else {
                                painter.circle_filled(center + egui::vec2(0.0, -3.0), 0.8, color);
                                painter.line_segment(
                                    [center + egui::vec2(0.0, -0.5), center + egui::vec2(0.0, 3.0)],
                                    stroke,
                                );
                            }
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&self.message)
                                        .font(egui::FontId::proportional(12.0))
                                        .color(theme::TEXT),
                                )
                                .wrap(),
                            );
                        });
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_and_status_toasts_render_with_long_messages() {
        for error in [false, true] {
            let ctx = egui::Context::default();
            let toast = StatusToast::new("Cannot open a file with a long path. ".repeat(20), error);
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(320.0, 480.0),
                    )),
                    ..Default::default()
                },
                |ctx| toast.show(ctx, Instant::now()),
            );
            assert!(!output.shapes.is_empty());
        }
    }

    #[test]
    fn expired_toast_does_not_render() {
        let ctx = egui::Context::default();
        let toast = StatusToast::new("Cannot decode image", true);
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            toast.show(ctx, toast.created + Duration::from_secs(5));
        });
        assert!(output.shapes.is_empty());
    }
}
