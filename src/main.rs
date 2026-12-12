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
}

impl RustMDownApp {
    fn new(paths: Vec<PathBuf>) -> Self {
        let mut app = Self {
            tabs: Vec::new(),
            current: 0,
            error: None,
        };

        if paths.is_empty() {
            let default = PathBuf::from("example.md");
            if default.exists() {
                app.add_tab(default);
            } else {
                app.tabs.push(Tab {
                    path: None,
                    content: "# RustMDown v1.0.2\n\nUsa **📂 Abrir** o **+ Añadir** para abrir varios `.md`.\n\n- Pestañas múltiples\n- Doble clic en sistema\n- Recarga individual\n\n```rust\nfn main() { println!(\"v1.0.2 multi-archivo\"); }\n```".to_string(),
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
        // evitar duplicados
        if let Some(idx) = self.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
            self.current = idx;
            // recargar contenido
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
            Err(e) => {
                self.error = Some(format!("No se pudo leer '{}': {}", path.display(), e));
            }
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
}

impl eframe::App for RustMDownApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.heading("RustMDown");
                ui.label(egui::RichText::new("v1.0.2").small().weak());
                ui.separator();
                if ui.button("📂 Abrir").clicked() {
                    self.open_dialog_multi();
                }
                if ui.button("➕ Añadir").clicked() {
                    self.open_dialog_multi();
                }
                if ui.button("🔄 Recargar").clicked() {
                    self.reload_current();
                }
                ui.separator();
                ui.label(egui::RichText::new(format!("{} archivos", self.tabs.len())).small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(tab) = self.tabs.get(self.current) {
                        if let Some(p) = &tab.path {
                            ui.label(egui::RichText::new(p.display().to_string()).small().weak().monospace());
                        }
                    }
                });
            });
        });

        // Tabs bar
        egui::TopBottomPanel::top("tabs_bar").show(ctx, |ui| {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for idx in 0..self.tabs.len() {
                        let title = self.tabs[idx].title();
                        let is_current = idx == self.current;
                        let label = if is_current {
                            egui::RichText::new(format!("● {}", title)).strong()
                        } else {
                            egui::RichText::new(title).weak()
                        };
                        let resp = ui.selectable_label(is_current, label);
                        if resp.clicked() {
                            self.current = idx;
                        }
                        // botón cerrar
                        if self.tabs.len() > 1 {
                            if ui.small_button("×").clicked() {
                                self.close_tab(idx);
                                break;
                            }
                        }
                        ui.separator();
                    }
                });
            });
        });

        // Left panel - lista archivos abiertos
        egui::SidePanel::left("left_panel").resizable(true).default_width(220.0).show(ctx, |ui| {
            ui.heading("Archivos abiertos");
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for idx in 0..self.tabs.len() {
                    let tab = &self.tabs[idx];
                    let is_current = idx == self.current;
                    let icon = if tab.path.is_some() { "📄" } else { "📝" };
                    let text = format!("{} {}", icon, tab.title());
                    if ui.selectable_label(is_current, text).clicked() {
                        self.current = idx;
                    }
                    if let Some(p) = &tab.path {
                        ui.label(egui::RichText::new(p.display().to_string()).small().weak());
                    }
                    ui.add_space(4.0);
                }
            });
            ui.separator();
            if ui.button("➕ Añadir más .md").clicked() {
                self.open_dialog_multi();
            }
            if ui.button("📂 Abrir múltiples").clicked() {
                self.open_dialog_multi();
            }
        });

        if let Some(err) = self.error.clone() {
            egui::TopBottomPanel::top("error").show(ctx, |ui| {
                ui.colored_label(egui::Color32::RED, err);
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.tabs.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label("No hay archivos abiertos. Usa 📂 Abrir.");
                });
                return;
            }
            let tab = &mut self.tabs[self.current];
            egui::ScrollArea::both().show(ui, |ui| {
                ui.add_space(8.0);
                CommonMarkViewer::new(format!("viewer-{}", self.current)).show(ui, &mut tab.cache, &tab.content);
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<PathBuf> = env::args().skip(1).map(PathBuf::from).collect();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 750.0])
            .with_title("RustMDown - Visor Markdown v1.0.2 (multi-archivo)"),
        ..Default::default()
    };

    eframe::run_native(
        "RustMDown",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Box::new(RustMDownApp::new(args))
        }),
    )
}
