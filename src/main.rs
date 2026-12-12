use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use std::{env, fs, path::PathBuf};

// ── Design Tokens ──────────────────────────────────────────────
// Regla 1: mismo radio, misma sombra, misma estructura → confianza
const RADIUS: f32 = 8.0;
const SAFE_OUTER: f32 = 16.0; // Regla 3: zona segura 16px
// Regla 4: protagonista único = visor central; resto secundario
// Regla 2: peso visual equilibrado, repartido

struct Tab {
    path: Option<PathBuf>,
    content: String,
    cache: CommonMarkCache,
}
impl Tab {
    fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or("sin título.md".to_string())
    }
}

struct RustMDownApp {
    tabs: Vec<Tab>,
    current: usize,
    error: Option<String>,
    zoom: f32,
    centered: bool,
    show_toc: bool,
    dark_mode: bool,
}

impl RustMDownApp {
    fn new(paths: Vec<PathBuf>) -> Self {
        let mut app = Self {
            tabs: Vec::new(),
            current: 0,
            error: None,
            zoom: 1.15,
            centered: true,
            show_toc: true,
            dark_mode: true,
        };
        if paths.is_empty() {
            let default = PathBuf::from("example.md");
            if default.exists() {
                app.add_tab(default);
            } else {
                app.tabs.push(Tab {
                    path: None,
                    content: "# RustMDown\n\nContenido protagonista centrado.\n\n```rust\nfn main() { println!(\"Hola\"); }\n```".to_string(),
                    cache: CommonMarkCache::default(),
                });
            }
        } else {
            for p in paths {
                app.add_tab(p);
            }
        }
        app
    }
    fn add_tab(&mut self, path: PathBuf) {
        if let Some(idx) = self.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
            self.current = idx;
            if let Ok(text) = fs::read_to_string(&path) {
                self.tabs[idx].content = text;
                self.tabs[idx].cache = CommonMarkCache::default();
                self.error = None;
            }
            return;
        }
        match fs::read_to_string(&path) {
            Ok(text) => {
                self.tabs.push(Tab { path: Some(path), content: text, cache: CommonMarkCache::default() });
                self.current = self.tabs.len() - 1;
                self.error = None;
            }
            Err(e) => self.error = Some(format!("No se pudo leer '{}': {}", path.display(), e)),
        }
    }
    fn reload_current(&mut self) {
        if let Some(path) = self.tabs.get(self.current).and_then(|t| t.path.clone()) {
            if let Ok(text) = fs::read_to_string(&path) {
                self.tabs[self.current].content = text;
                self.tabs[self.current].cache = CommonMarkCache::default();
                self.error = None;
            } else {
                self.error = Some(format!("Error al recargar '{}'", path.display()));
            }
        }
    }
    fn open_dialog_multi(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown"])
            .pick_files()
        {
            for p in paths { self.add_tab(p); }
        }
    }
    fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 { return; }
        self.tabs.remove(idx);
        if self.current >= self.tabs.len() { self.current = self.tabs.len() - 1; }
        else if idx < self.current { self.current -= 1; }
    }
    // Tokens: radio y sombra unificados (Regla 1)
    fn card_frame(&self, is_active: bool) -> egui::Frame {
        let rounding = egui::Rounding::same(RADIUS);
        let stroke = egui::Stroke::new(
            1.0_f32,
            if self.dark_mode { egui::Color32::from_rgb(48, 54, 61) } else { egui::Color32::from_rgb(208, 215, 222) },
        );
        let fill = if is_active {
            if self.dark_mode { egui::Color32::from_rgb(22, 27, 34) } else { egui::Color32::WHITE }
        } else {
            egui::Color32::TRANSPARENT
        };
        // Misma sombra para todas las tarjetas
        let shadow = egui::epaint::Shadow {
            extrusion: 8.0,
            color: if self.dark_mode { egui::Color32::from_black_alpha(40) } else { egui::Color32::from_black_alpha(12) },
        };
        egui::Frame::none()
            .rounding(rounding)
            .stroke(stroke)
            .fill(fill)
            .shadow(shadow)
            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
    }
    fn protagonist_frame(&self) -> egui::Frame {
        // Protagonista: misma radio/sombra que tarjetas, pero con peso visual mayor (Regla 4)
        let rounding = egui::Rounding::same(RADIUS);
        let stroke = egui::Stroke::new(
            1.0_f32,
            if self.dark_mode { egui::Color32::from_rgb(48, 54, 61) } else { egui::Color32::from_rgb(208, 215, 222) },
        );
        let shadow = egui::epaint::Shadow {
            extrusion: 16.0,
            color: if self.dark_mode { egui::Color32::from_black_alpha(35) } else { egui::Color32::from_black_alpha(10) },
        };
        egui::Frame::none()
            .rounding(rounding)
            .stroke(stroke)
            .fill(if self.dark_mode { egui::Color32::from_rgb(15, 20, 25) } else { egui::Color32::WHITE })
            .shadow(shadow)
            .inner_margin(egui::Margin::symmetric(28.0, 24.0))
    }
    fn apply_readability_style(&self, ctx: &egui::Context) {
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(10.0, 14.0);
            style.spacing.button_padding = egui::vec2(10.0, 6.0);
            style.spacing.indent = 22.0;
            style.spacing.window_margin = egui::Margin::same(SAFE_OUTER);
            style.text_styles.get_mut(&egui::TextStyle::Body).unwrap().size = 16.0;
            style.text_styles.get_mut(&egui::TextStyle::Heading).unwrap().size = 22.0;
            style.text_styles.get_mut(&egui::TextStyle::Monospace).unwrap().size = 14.0;
            style.text_styles.get_mut(&egui::TextStyle::Small).unwrap().size = 12.5;
            style.text_styles.get_mut(&egui::TextStyle::Button).unwrap().size = 14.0;
            style.spacing.scroll.bar_width = 10.0;
            style.spacing.scroll.bar_outer_margin = 4.0;
        });
        if (ctx.zoom_factor() - self.zoom).abs() > 0.01 { ctx.set_zoom_factor(self.zoom); }
    }
    fn dark_visuals() -> egui::Visuals {
        let mut v = egui::Visuals::dark();
        v.window_fill = egui::Color32::from_rgb(13, 17, 23);
        v.panel_fill = egui::Color32::from_rgb(13, 17, 23);
        v.extreme_bg_color = egui::Color32::from_rgb(22, 27, 34);
        v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(22, 27, 34);
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(33, 38, 45);
        v
    }
    fn light_visuals() -> egui::Visuals {
        let mut v = egui::Visuals::light();
        v.window_fill = egui::Color32::from_rgb(246, 248, 250);
        v.panel_fill = egui::Color32::from_rgb(246, 248, 250);
        v.extreme_bg_color = egui::Color32::WHITE;
        v.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(230, 233, 236);
        v.override_text_color = Some(egui::Color32::from_rgb(36, 41, 47));
        v
    }
}

impl eframe::App for RustMDownApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode { Self::dark_visuals() } else { Self::light_visuals() });
        self.apply_readability_style(ctx);

        // Regla 2: peso visual equilibrado - top bar ligera, repartida en 3 zonas
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            // Zona segura: padding interno (Regla 3)
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(SAFE_OUTER, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Izquierda: protagonista no es top bar → peso ligero
                        ui.heading(egui::RichText::new("RustMDown").size(17.0).strong().color(if self.dark_mode { egui::Color32::from_rgb(230,237,243)} else { egui::Color32::from_rgb(36,41,47)}));
                        ui.separator();
                        if ui.button("📂 Abrir").clicked() { self.open_dialog_multi(); }
                        if ui.button("➕ Añadir").clicked() { self.open_dialog_multi(); }
                        if ui.button("🔄").on_hover_text("Recargar").clicked() { self.reload_current(); }
                        ui.separator();
                        // Centro: controles secundarios, peso medio, sin amontonar
                        ui.label(egui::RichText::new("Aa").small().weak());
                        if ui.small_button("−").clicked() { self.zoom = (self.zoom - 0.1).clamp(0.8, 2.0); }
                        ui.label(egui::RichText::new(format!("{:.0}%", self.zoom*100.0)).small().monospace());
                        if ui.small_button("+").clicked() { self.zoom = (self.zoom + 0.1).clamp(0.8, 2.0); }
                        ui.separator();
                        ui.checkbox(&mut self.centered, egui::RichText::new("Centrado").small());
                        ui.checkbox(&mut self.show_toc, egui::RichText::new("Índice").small());
                        // Derecha: peso ligero, empuja al extremo para equilibrar (Regla 2)
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mode = if self.dark_mode { "☀️" } else { "🌙" };
                            if ui.button(mode).on_hover_text("Modo claro/oscuro").clicked() { self.dark_mode = !self.dark_mode; }
                            ui.separator();
                            ui.label(egui::RichText::new(format!("{} archivos", self.tabs.len())).small().weak());
                            if let Some(tab) = self.tabs.get(self.current) {
                                if let Some(p) = &tab.path {
                                    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                                    let mut job = egui::text::LayoutJob::single_section(name, egui::TextFormat { font_id: egui::FontId::monospace(11.0), color: egui::Color32::from_gray(140), ..Default::default() });
                                    job.wrap.max_width = 220.0; job.wrap.max_rows = 1;
                                    ui.label(egui::WidgetText::from(job).weak());
                                }
                            }
                        });
                    });
                });
        });

        // Pestañas: tarjetas iguales, mismo radio/sombra (Regla 1), peso secundario
        egui::TopBottomPanel::top("tabs_bar").show(ctx, |ui| {
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(SAFE_OUTER, 6.0))
                .show(ui, |ui| {
                    egui::ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for idx in 0..self.tabs.len() {
                                let title = self.tabs[idx].title();
                                let is_current = idx == self.current;
                                let label = if is_current {
                                    egui::RichText::new(format!("● {}", title)).strong().size(13.0)
                                } else {
                                    egui::RichText::new(title).weak().size(13.0).color(egui::Color32::from_gray(140))
                                };
                                // Misma estructura de tarjeta para todas (Regla 1)
                                let frame = self.card_frame(is_current);
                                frame.show(ui, |ui| {
                                    if ui.selectable_label(is_current, label).clicked() { self.current = idx; }
                                });
                                if self.tabs.len() > 1 {
                                    let close_clicked = ui.scope(|ui| {
                                        let mut style = (**ui.style()).clone();
                                        let border = egui::Stroke::new(1.0_f32, if self.dark_mode { egui::Color32::from_rgb(58,64,71)} else { egui::Color32::from_rgb(180,188,196)});
                                        style.visuals.widgets.inactive.bg_stroke = border;
                                        style.visuals.widgets.inactive.rounding = egui::Rounding::same(RADIUS);
                                        style.visuals.widgets.inactive.bg_fill = if self.dark_mode { egui::Color32::from_rgb(33,38,45)} else { egui::Color32::from_rgb(240,243,246)};
                                        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(248,81,73));
                                        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(248,81,73).linear_multiply(0.15);
                                        style.visuals.widgets.hovered.rounding = egui::Rounding::same(RADIUS);
                                        style.visuals.widgets.active.rounding = egui::Rounding::same(RADIUS);
                                        ui.set_style(style);
                                        ui.add(egui::Button::new(egui::RichText::new("×").size(14.0).strong()).small()).on_hover_text("Cerrar").clicked()
                                    }).inner;
                                    if close_clicked { self.close_tab(idx); break; }
                                }
                                if idx + 1 < self.tabs.len() { ui.separator(); }
                            }
                        });
                    });
                });
        });

        // Índice: tarjeta secundaria, mismo radio/sombra, peso ligero (no compite con protagonista)
        if self.show_toc {
            egui::SidePanel::left("left_panel")
                .resizable(true)
                .default_width(220.0)
                .frame(egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(12.0, 12.0))
                    .outer_margin(egui::Margin { left: SAFE_OUTER, right: 8.0, top: 8.0, bottom: SAFE_OUTER })
                )
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.heading(egui::RichText::new("Archivos").size(15.0).strong().weak());
                    ui.add_space(8.0);
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 10.0;
                        for idx in 0..self.tabs.len() {
                            let is_current = idx == self.current;
                            let title = self.tabs[idx].title().clone();
                            // Tarjeta igual para todos los items (Regla 1)
                            let frame = self.card_frame(is_current);
                            // Para items no activos, hacer fondo transparente pero mantener estructura (mismo radio/sombra invisible)
                            let mut f = frame;
                            if !is_current { f.fill = egui::Color32::TRANSPARENT; f.shadow.color = egui::Color32::TRANSPARENT; f.stroke.color = egui::Color32::TRANSPARENT; }
                            f.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(if self.tabs[idx].path.is_some() {"📄"} else {"📝"}).size(13.0).weak());
                                    if ui.selectable_label(is_current, egui::RichText::new(title).size(13.5)).clicked() { self.current = idx; }
                                });
                            });
                        }
                    });
                    ui.separator();
                    ui.add_space(8.0);
                    // Botón protagonista secundario pero con misma estructura
                    self.card_frame(false).show(ui, |ui| {
                        if ui.add_sized([ui.available_width(), 28.0], egui::Button::new("➕ Añadir .md")).clicked() { self.open_dialog_multi(); }
                    });
                });
        }

        if let Some(err) = self.error.clone() {
            egui::TopBottomPanel::top("error").show(ctx, |ui| {
                egui::Frame::none().inner_margin(egui::Margin::symmetric(SAFE_OUTER, 6.0)).show(ui, |ui| {
                    ui.colored_label(egui::Color32::from_rgb(248,81,73), egui::RichText::new(err).size(13.0));
                });
            });
        }

        // Protagonista único: visor central (Regla 4) - mayor peso, centrado, zona segura
        egui::CentralPanel::default()
            .frame(egui::Frame::none().inner_margin(egui::Margin::same(0.0)).outer_margin(egui::Margin::same(0.0)))
            .show(ctx, |ui| {
            if self.tabs.is_empty() {
                ui.centered_and_justified(|ui| { ui.label(egui::RichText::new("No hay archivos. Usa 📂 Abrir.").size(16.0).weak()); });
                return;
            }
            egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                ui.add_space(SAFE_OUTER);
                let available_width = ui.available_width();
                let content_width = if self.centered { (760.0_f32).min(available_width - SAFE_OUTER*2.0) } else { available_width - SAFE_OUTER*2.0 };
                let outer_pad = if self.centered { ((available_width - content_width)/2.0).max(0.0) } else { SAFE_OUTER };
                // Zona segura: outer_pad garantiza margen en 4 lados (Regla 3)
                egui::Frame::none().outer_margin(egui::Margin::symmetric(outer_pad, 0.0)).show(ui, |ui| {
                    ui.set_max_width(content_width);
                    self.protagonist_frame().show(ui, |ui| {
                        ui.style_mut().spacing.item_spacing.y = 14.0;
                        let tab = &mut self.tabs[self.current];
                        CommonMarkViewer::new(format!("viewer-{}", self.current))
                            .indentation_spaces(4)
                            .max_image_width(Some(700))
                            .show_alt_text_on_hover(true)
                            .show(ui, &mut tab.cache, &tab.content);
                        ui.add_space(16.0);
                        ui.separator();
                        ui.add_space(4.0);
                        // Pie ligero, no compite con protagonista
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("— {} · {} caracteres", tab.title(), tab.content.len())).small().weak().italics().color(egui::Color32::from_gray(130)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new("RustMDown · lectura").small().weak().color(egui::Color32::from_gray(120)));
                            });
                        });
                    });
                });
                ui.add_space(SAFE_OUTER);
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<PathBuf> = env::args().skip(1).map(PathBuf::from).collect();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("RustMDown")
            .with_icon(eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..]).unwrap_or_default()),
        ..Default::default()
    };
    eframe::run_native("RustMDown", options, Box::new(|cc| {
        cc.egui_ctx.set_visuals(RustMDownApp::dark_visuals());
        Box::new(RustMDownApp::new(args))
    }))
}
