use eframe::egui::{self, Align, Context, Layout, RichText, Vec2};

mod theme;

const APP_TITLE: &str = "MyApp";

#[cfg(target_os = "macos")]
mod traffic_lights {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSView, NSWindow, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use crate::theme::HEADER_HEIGHT;

    /// Standard macOS titlebar height where the traffic lights are centered.
    const TITLEBAR_HEIGHT: f64 = 28.0;

    pub struct Adjuster {
        window: Retained<NSWindow>,
        applied: bool,
    }

    impl Adjuster {
        pub fn from_creation_context(cc: &eframe::CreationContext<'_>) -> Option<Self> {
            MainThreadMarker::new()?;
            let handle = cc.window_handle().ok()?;
            let RawWindowHandle::AppKit(appkit) = handle.as_ref() else {
                return None;
            };
            // SAFETY: the raw window handle provides a valid NSView pointer for
            // the lifetime of the window, and we are on the main thread.
            let view = unsafe { Retained::<NSView>::retain(appkit.ns_view.as_ptr().cast()) }?;
            let window = view.window()?;
            Some(Self {
                window,
                applied: false,
            })
        }

        /// Shift the macOS traffic lights down so they sit centered in the
        /// taller custom header instead of the standard 28pt titlebar.
        pub fn apply_once(&mut self) {
            if self.applied {
                return;
            }
            self.applied = true;

            let shift = f64::from(HEADER_HEIGHT) / 2.0 - TITLEBAR_HEIGHT / 2.0;
            if shift <= 0.0 {
                return;
            }

            for button in [
                NSWindowButton::CloseButton,
                NSWindowButton::MiniaturizeButton,
                NSWindowButton::ZoomButton,
            ] {
                if let Some(btn) = self.window.standardWindowButton(button) {
                    let mut frame = btn.frame();
                    frame.origin.y -= shift;
                    btn.setFrame(frame);
                }
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod traffic_lights {
    pub struct Adjuster;

    impl Adjuster {
        pub fn from_creation_context(_cc: &eframe::CreationContext<'_>) -> Option<Self> {
            None
        }

        pub fn apply_once(&mut self) {}
    }
}

struct App {
    traffic_lights: Option<traffic_lights::Adjuster>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            traffic_lights: traffic_lights::Adjuster::from_creation_context(cc),
        }
    }

    fn draw_header(&self, ctx: &Context) {
        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::none().fill(theme::PANEL).inner_margin(egui::Margin {
                left: 10.0,
                right: 10.0,
                top: 0.0,
                bottom: 4.0,
            }))
            .show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), theme::HEADER_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        // Keep the macOS traffic lights clear of the header content.
                        ui.add_space(theme::TRAFFIC_LIGHTS_INSET);
                        ui.label(RichText::new(APP_TITLE).color(theme::TEXT).size(12.0));
                    },
                );
            });
    }

    fn draw_workspace(&self, ctx: &Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG))
            .show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("Hello, world!").color(theme::TEXT).size(16.0));
                });
            });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if let Some(adjuster) = &mut self.traffic_lights {
            adjuster.apply_once();
        }
        ctx.set_visuals(egui::Visuals::dark());
        self.draw_header(ctx);
        self.draw_workspace(ctx);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 640.0])
            .with_min_inner_size([900.0, 560.0])
            .with_title(APP_TITLE)
            .with_title_shown(false)
            .with_titlebar_shown(false)
            .with_fullsize_content_view(true),
        ..Default::default()
    };
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
