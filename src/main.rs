use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use std::{env, fs, path::PathBuf};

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
}

impl RustMDownApp {
    fn new(paths: Vec<PathBuf>) -> Self {
        let mut app = Self {
            tabs: Vec::new(),
            current: 0,
            error: None,
            zoom: 1.15, // +15% para legibilidad
            centered: true,
            show_toc: true,
        };

        if paths.is_empty() {
            let default = PathBuf::from("example.md");
            if default.exists() {
                app.add_tab(default);
            } else {
                app.tabs.push(Tab {
                    path: None,
                    content: "# RustMDown v1.0.3\n\n**Mejora de legibilidad** aplicada.\n\n## Qué cambió\n- Tipografía más grande y espaciado generoso\n- Ancho centrado óptimo (70ch) para lectura\n- Contraste suavizado, fondo #0d1117 → #0f1419\n- Zoom A-/A+ y control de ancho\n- Bloques de código con tema oscuro legible\n- Tablas y citas con padding mejorado\n\n```rust\nfn main() {\n    println!(\"Legibilidad v1.0.3\");\n}\n```\n\n> Usa los controles arriba para ajustar zoom y ancho.\n\n| Elemento | Mejora |\n|----------|--------|\n| Texto | 16px, interlineado 1.6 |\n| Código | Fondo #161b22, borde suave |\n| Tabla | Celdas con padding 10px |".to_string(),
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
                self.tabs.push(Tab {
                    path: Some(path),
                    content: text,
                    cache: CommonMarkCache::default(),
                });
                self.current = self.tabs.len() - 1;
                self.error = None;
            }
            Err(e) => self.error = Some(format!("No se pudo leer '{}': {}", path.display(), e)),
        }
    }

    fn reload_current(&mut self) {
        if let Some(path) = self.tabs.get(self.current).and_then(|t| t.path.clone()) {
            match fs::read_to_string(&path) {
                Ok(text) => {
                    self.tabs[self.current].content = text;
                    self.tabs[self.current].cache = CommonMarkCache::default();
                    self.error = None;
                }
                Err(e) => self.error = Some(format!("Error al recargar '{}': {}", path.display(), e)),
            }
        }
    }

    fn open_dialog_multi(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown"])
            .add_filter("Todos", &["*"])
            .pick_files()
        {
            for p in paths {
                self.add_tab(p);
            }
        }
    }

    fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 {
            return;
        }
        self.tabs.remove(idx);
        if self.current >= self.tabs.len() {
            self.current = self.tabs.len() - 1;
        } else if idx < self.current {
            self.current -= 1;
        }
    }

    fn apply_readability_style(&self, ctx: &egui::Context) {
        // Ajuste global de estilo para legibilidad
        ctx.style_mut(|style| {
            // Espaciado más aireado
            style.spacing.item_spacing = egui::vec2(10.0, 10.0);
            style.spacing.button_padding = egui::vec2(10.0, 6.0);
            style.spacing.indent = 22.0;
            style.spacing.window_margin = egui::Margin::same(12.0);
            // Texto más grande y legible
            style.text_styles.get_mut(&egui::TextStyle::Body).unwrap().size = 16.0;
            style.text_styles.get_mut(&egui::TextStyle::Heading).unwrap().size = 22.0;
            style.text_styles.get_mut(&egui::TextStyle::Monospace).unwrap().size = 14.0;
            style.text_styles.get_mut(&egui::TextStyle::Small).unwrap().size = 12.5;
            style.text_styles.get_mut(&egui::TextStyle::Button).unwrap().size = 14.0;
            // Scrollbar más visible
            style.spacing.scroll.bar_width = 10.0;
            style.spacing.scroll.bar_outer_margin = 4.0;
        });

        if (ctx.zoom_factor() - self.zoom).abs() > 0.01 {
            ctx.set_zoom_factor(self.zoom);
        }
    }
}

impl eframe::App for RustMDownApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_readability_style(ctx);

        // Top bar con controles de legibilidad
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.heading(egui::RichText::new("RustMDown").size(18.0).strong());
                ui.label(egui::RichText::new("v1.0.3").small().weak());
                ui.separator();
                if ui.button("📂 Abrir").on_hover_text("Abrir múltiples .md").clicked() {
                    self.open_dialog_multi();
                }
                if ui.button("➕ Añadir").on_hover_text("Añadir más archivos").clicked() {
                    self.open_dialog_multi();
                }
                if ui.button("🔄 Recargar").clicked() {
                    self.reload_current();
                }
                ui.separator();
                // Controles legibilidad
                ui.label(egui::RichText::new("Legibilidad:").small().strong());
                if ui.button("A-").on_hover_text("Reducir zoom").clicked() {
                    self.zoom = (self.zoom - 0.1).clamp(0.8, 2.0);
                }
                ui.label(format!("{:.0}%", self.zoom * 100.0));
                if ui.button("A+").on_hover_text("Aumentar zoom").clicked() {
                    self.zoom = (self.zoom + 0.1).clamp(0.8, 2.0);
                }
                ui.separator();
                let mut centered = self.centered;
                if ui.checkbox(&mut centered, "Centrado").on_hover_text("Ancho óptimo 70ch centrado").changed() {
                    self.centered = centered;
                }
                let mut toc = self.show_toc;
                if ui.checkbox(&mut toc, "Índice").changed() {
                    self.show_toc = toc;
                }
                ui.separator();
                ui.label(egui::RichText::new(format!("{} archivos", self.tabs.len())).small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(tab) = self.tabs.get(self.current) {
                        if let Some(p) = &tab.path {
                            ui.label(egui::RichText::new(p.display().to_string()).small().weak().monospace().color(egui::Color32::from_gray(160)));
                        }
                    }
                });
            });
        });

        // Pestañas con mejor legibilidad
        egui::TopBottomPanel::top("tabs_bar").show(ctx, |ui| {
            ui.style_mut().override_text_style = Some(egui::TextStyle::Small);
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for idx in 0..self.tabs.len() {
                        let title = self.tabs[idx].title();
                        let is_current = idx == self.current;
                        let label = if is_current {
                            egui::RichText::new(format!("● {}", title)).strong().size(13.0)
                        } else {
                            egui::RichText::new(title).weak().size(13.0)
                        };
                        // Frame para pestaña activa más legible
                        let frame = if is_current {
                            egui::Frame::none()
                                .fill(egui::Color32::from_rgb(22, 27, 34))
                                .rounding(6.0)
                                .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                        } else {
                            egui::Frame::none().inner_margin(egui::Margin::symmetric(8.0, 4.0))
                        };
                        frame.show(ui, |ui| {
                            if ui.selectable_label(is_current, label).clicked() {
                                self.current = idx;
                            }
                        });
                        if self.tabs.len() > 1 {
                            if ui.small_button("×").on_hover_text("Cerrar pestaña").clicked() {
                                self.close_tab(idx);
                                break;
                            }
                        }
                        if idx + 1 < self.tabs.len() {
                            ui.separator();
                        }
                    }
                });
            });
        });

        // Panel izquierdo - índice / lista
        if self.show_toc {
            egui::SidePanel::left("left_panel").resizable(true).default_width(240.0).show(ctx, |ui| {
                ui.style_mut().override_text_style = Some(egui::TextStyle::Body);
                ui.add_space(8.0);
                ui.heading(egui::RichText::new("Archivos").size(16.0).strong());
                ui.add_space(6.0);
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for idx in 0..self.tabs.len() {
                        let tab = &self.tabs[idx];
                        let is_current = idx == self.current;
                        let icon = if tab.path.is_some() { "📄" } else { "📝" };
                        let bg = if is_current {
                            egui::Color32::from_rgb(22, 27, 34)
                        } else {
                            egui::Color32::TRANSPARENT
                        };
                        egui::Frame::none().fill(bg).rounding(6.0).inner_margin(egui::Margin::symmetric(8.0, 6.0)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(icon).size(14.0));
                                if ui.selectable_label(is_current, egui::RichText::new(tab.title()).size(14.0).strong()).clicked() {
                                    self.current = idx;
                                }
                            });
                            if let Some(p) = &tab.path {
                                ui.label(egui::RichText::new(p.display().to_string()).small().weak().size(11.0));
                            }
                        });
                    }
                });
                ui.separator();
                ui.add_space(6.0);
                if ui.button(egui::RichText::new("➕ Añadir más .md").size(13.0)).clicked() {
                    self.open_dialog_multi();
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Doble clic en .md → abre aquí.").small().weak().italics());
            });
        }

        if let Some(err) = self.error.clone() {
            egui::TopBottomPanel::top("error").show(ctx, |ui| {
                ui.colored_label(egui::Color32::from_rgb(248, 81, 73), egui::RichText::new(err).size(13.0));
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.tabs.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("No hay archivos abiertos. Usa 📂 Abrir.").size(16.0).weak());
                });
                return;
            }
            // Contenedor de lectura centrado
            egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                ui.add_space(12.0);
                // Frame centrado para ancho óptimo
                let available_width = ui.available_width();
                let content_width = if self.centered {
                    (760.0_f32).min(available_width - 40.0)
                } else {
                    available_width - 24.0
                };
                ui.horizontal(|ui| {
                    if self.centered {
                        let pad = ((available_width - content_width) / 2.0).max(0.0);
                        ui.add_space(pad);
                    }
                    ui.vertical(|ui| {
                        ui.set_max_width(content_width);
                        // Fondo suave para área de lectura
                        egui::Frame::none()
                            .fill(egui::Color32::from_rgb(15, 20, 25))
                            .rounding(10.0)
                            .inner_margin(egui::Margin::symmetric(28.0, 24.0))
                            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(48, 54, 61)))
                            .show(ui, |ui| {
                                ui.style_mut().spacing.item_spacing.y = 10.0;
                                let tab = &mut self.tabs[self.current];
                                // Viewer con opciones de legibilidad
                                CommonMarkViewer::new(format!("viewer-{}", self.current))
                                    .indentation_spaces(4)
                                    .max_image_width(Some(700))
                                    .show_alt_text_on_hover(true)
                                    .show(ui, &mut tab.cache, &tab.content);
                                ui.add_space(12.0);
                                ui.separator();
                                ui.label(egui::RichText::new(format!("— {} · {} caracteres", tab.title(), tab.content.len())).small().weak().italics());
                            });
                    });
                });
                ui.add_space(24.0);
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<PathBuf> = env::args().skip(1).map(PathBuf::from).collect();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("RustMDown v1.0.3 — Legibilidad mejorada"),
        ..Default::default()
    };

    eframe::run_native(
        "RustMDown",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            // Paleta más suave para lectura prolongada
            visuals.window_fill = egui::Color32::from_rgb(13, 17, 23);
            visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23);
            visuals.extreme_bg_color = egui::Color32::from_rgb(22, 27, 34);
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(22, 27, 34);
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(33, 38, 45);
            cc.egui_ctx.set_visuals(visuals);
            Box::new(RustMDownApp::new(args))
        }),
    )
}
