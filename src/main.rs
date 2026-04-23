//! Nebulux -- single-file desktop app rendering a Perlin noise flow field with 5,000 particles.

use eframe::egui;
use nebulux::flow::FlowField;
use nebulux::particle::{Particle, ParticleParams};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Main application state.
pub struct NebuluxApp {
    /// All particles in the simulation.
    particles: Vec<Particle>,
    /// The noise-driven flow field.
    flow: FlowField,
    /// Seeded RNG for spawning particles.
    rng: StdRng,
    /// Mouse position in screen coords, or `None` if not available.
    mouse_pos: Option<[f32; 2]>,
}

impl NebuluxApp {
    /// Create a new `NebuluxApp`.
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut rng = StdRng::seed_from_u64(42);
        let seed = rng.gen::<u64>();
        let size = cc.egui_ctx.screen_rect().size();
        let screen = [size.x, size.y];

        let flow = FlowField::new(seed);
        let particles: Vec<_> = (0..5000)
            .map(|_| Particle::spawn(&mut rng, &flow, screen))
            .collect();

        Self {
            particles,
            flow: FlowField::new(seed),
            rng,
            mouse_pos: None,
        }
    }

    /// Run one physics frame.
    fn tick(&mut self, ctx: &egui::Context) {
        self.mouse_pos = ctx.pointer_latest_pos().map(|pos| [pos.x, pos.y]);
        self.flow.tick(1.0 / 60.0);

        let params = ParticleParams::default();
        let screen = ctx.screen_rect().size();
        let screen = [screen.x, screen.y];

        for p in &mut self.particles {
            p.update(&self.flow, &mut self.rng, &params, self.mouse_pos, screen);
        }
    }

    /// Render one frame.
    fn render(&self, ctx: &egui::Context) {
        let painter = ctx.layer_painter(egui::LayerId::background());

        // Solid dark base — stable background every frame. No canvas accumulation.
        painter.rect_filled(
            ctx.screen_rect(),
            0.0,
            egui::Color32::from_rgba_unmultiplied(4, 4, 8, 255),
        );

        for p in &self.particles {
            let (
                trail_start,
                trail_end,
                trail_alpha,
                main_start,
                main_end,
                col,
                main_alpha,
                stroke_width,
            ) = p.visual_attributes();

            // Draw the dim trail (ghost) behind the particle.
            let trail_color = egui::Color32::from_rgba_unmultiplied(col[0], col[1], col[2], trail_alpha);
            painter.line_segment(
                [egui::pos2(trail_start[0], trail_start[1]), egui::pos2(trail_end[0], trail_end[1])],
                egui::Stroke::new(1.0, trail_color),
            );

            // Draw the bright main streak (the visible "spark").
            let main_color = egui::Color32::from_rgba_unmultiplied(col[0], col[1], col[2], main_alpha);
            painter.line_segment(
                [egui::pos2(main_start[0], main_start[1]), egui::pos2(main_end[0], main_end[1])],
                egui::Stroke::new(stroke_width, main_color),
            );
        }
    }

    fn draw_hud(&self, ctx: &egui::Context) {
        egui::Window::new("Nebulux")
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label("Perlin Flow Field");
                ui.label("5000 Particles");
            });
    }
}

impl eframe::App for NebuluxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        self.tick(ctx);
        self.render(ctx);
        self.draw_hud(ctx);

        ctx.request_repaint();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Non-zero alpha preserves the backbuffer for trails while preventing
        // the OS from filling gaps between frames (which causes flickering/strobing).
        // Each frame, egui blends this color over the previous frame's content,
        // creating gradual persistence and fade.
        [4.0 / 255.0, 4.0 / 255.0, 8.0 / 255.0, 0.0]
    }
}

fn main() -> Result<(), eframe::Error> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 900.0])
            .with_min_inner_size([600.0, 400.0])
            .with_decorations(true),
        ..Default::default()
    };

    eframe::run_native(
        "Nebulux",
        native_options,
        Box::new(|cc| Ok(Box::new(NebuluxApp::new(cc)))),
    )
}
