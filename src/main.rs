use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use std::{env, fs, path::PathBuf};

// ── Paleta spec ──
const BG_CARBON: egui::Color32 = egui::Color32::from_rgb(0x0D, 0x10, 0x14);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(0x14, 0x19, 0x1F);
const TEXT_LIGHT: egui::Color32 = egui::Color32::from_rgb(0xE7, 0xEB, 0xEF);
const ACCENT_BLUE: egui::Color32 = egui::Color32::from_rgb(0x21, 0xA8, 0xD8);
const BORDER_DARK: egui::Color32 = egui::Color32::from_rgb(0x1E, 0x24, 0x2E);
const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(0x8B, 0x95, 0xA1);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(0x6B, 0x74, 0x80);

// Light theme derived
const BG_LIGHT: egui::Color32 = egui::Color32::from_rgb(0xF6, 0xF8, 0xFA);
const SURFACE_LIGHT: egui::Color32 = egui::Color32::WHITE;
const TEXT_DARK: egui::Color32 = egui::Color32::from_rgb(0x0D, 0x10, 0x14);
const BORDER_LIGHT: egui::Color32 = egui::Color32::from_rgb(0xE1, 0xE4, 0xE8);

const RADIUS: f32 = 8.0;
const SAFE_OUTER: f32 = 16.0;

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // Geist para interfaz - mantener fallback por defecto para emoji y símbolos
    fonts.font_data.insert(
        "Geist".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Geist-Regular.ttf")),
    );
    fonts.font_data.insert(
        "Geist_Bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Geist-Bold.ttf")),
    );
    fonts.font_data.insert(
        "GeistMono".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/GeistMono-Regular.ttf")),
    );
    fonts.font_data.insert(
        "GeistMono_Bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/GeistMono-Bold.ttf")),
    );
    // Insertar Geist al frente pero mantener fallback (emoji, símbolos) - fix "?" iconos
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "Geist".to_owned());
    fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "GeistMono".to_owned());
    // Asegurar que Proportional tenga fallback a default y Monospace también
    ctx.set_fonts(fonts);
}

fn extract_headings(md: &str) -> Vec<(u8, String)> {
    let mut out = Vec::new();
    for line in md.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            let level = t.chars().take_while(|&c| c == '#').count().min(6) as u8;
            if level == 0 { continue; }
            let text = t[level as usize..].trim().trim_matches('#').trim().to_string();
            if !text.is_empty() {
                out.push((level, text));
            }
        }
    }
    out
}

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
    fn headings(&self) -> Vec<(u8, String)> {
        extract_headings(&self.content)
    }
}

struct RustMDownApp {
    tabs: Vec<Tab>,
    current: usize,
    error: Option<String>,
    zoom: f32,
    centered: bool,
    show_library: bool,
    show_index: bool,
    dark_mode: bool,
    scroll_target: Option<f32>,
}

impl RustMDownApp {
    fn new(paths: Vec<PathBuf>) -> Self {
        let mut app = Self {
            tabs: Vec::new(),
            current: 0,
            error: None,
            zoom: 1.0, // 100% default, generoso
            centered: true,
            show_library: true,
            show_index: true,
            dark_mode: true,
            scroll_target: None,
        };
        if paths.is_empty() {
            let default = PathBuf::from("example.md");
            if default.exists() {
                app.add_tab(default);
            } else {
                app.tabs.push(Tab {
                    path: None,
                    content: "# RustMDown\n\nHerramienta de lectura técnica, sobria y enfocada.\n\nLa interfaz acompaña al documento, no compite con él.\n\n## Listas con marcadores visibles\n\n- Elemento con marcador claro\n- Otro elemento\n  - Subitem indentado\n\n## Cita con guía azul\n\n> La cita se distingue con una guía azul sutil a la izquierda.\n> Texto secundario legible.\n\n## Código\n\n```rust\nfn main() {\n    // Geist Mono para código\n    println!(\"Hola RustMDown\");\n}\n```\n\n| Col | Valor |\n|-----|-------|\n| A   | 1     |\n| B   | 2     |\n".to_string(),
                    cache: CommonMarkCache::default(),
                });
            }
        } else {
            for p in paths { app.add_tab(p); }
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
            }
        }
    }
    fn open_dialog_multi(&mut self) {
        if let Some(paths) = rfd::FileDialog::new().add_filter("Markdown", &["md"]).pick_files() {
            for p in paths { self.add_tab(p); }
        }
    }
    fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 { return; }
        self.tabs.remove(idx);
        if self.current >= self.tabs.len() { self.current = self.tabs.len() - 1; }
        else if idx < self.current { self.current -= 1; }
    }
    fn card_frame(&self, active: bool) -> egui::Frame {
        let rounding = egui::Rounding::same(RADIUS);
        let stroke = egui::Stroke::new(1.0_f32, if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT });
        // Fix transparencia: no usar TRANSPARENT para inactivos, usar fondo sólido del panel para evitar ghosting al hacer scroll con MD grandes
        let fill = if active {
            if self.dark_mode { SURFACE } else { SURFACE_LIGHT }
        } else {
            if self.dark_mode { BG_CARBON } else { BG_LIGHT }
        };
        let shadow_color = if active {
            if self.dark_mode { egui::Color32::from_black_alpha(30) } else { egui::Color32::from_black_alpha(10) }
        } else {
            egui::Color32::TRANSPARENT
        };
        let shadow = egui::epaint::Shadow { extrusion: if active { 8.0 } else { 2.0 }, color: shadow_color };
        let stroke_color = if active { if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT } } else { egui::Color32::from_rgba_unmultiplied(0,0,0,0) };
        egui::Frame::none().rounding(rounding).stroke(egui::Stroke::new(1.0_f32, stroke_color)).fill(fill).shadow(shadow).inner_margin(egui::Margin::symmetric(10.0, 6.0))
    }
    fn protagonist_frame(&self) -> egui::Frame {
        let rounding = egui::Rounding::same(RADIUS);
        let stroke = egui::Stroke::new(1.0_f32, if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT });
        let shadow = egui::epaint::Shadow { extrusion: 12.0, color: if self.dark_mode { egui::Color32::from_black_alpha(25) } else { egui::Color32::from_black_alpha(8) } };
        egui::Frame::none().rounding(rounding).stroke(stroke).fill(if self.dark_mode { SURFACE } else { SURFACE_LIGHT }).shadow(shadow).inner_margin(egui::Margin::symmetric(28.0, 24.0))
    }
    fn apply_style(&self, ctx: &egui::Context) {
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(10.0, 14.0);
            style.spacing.button_padding = egui::vec2(10.0, 6.0);
            style.spacing.indent = 22.0;
            style.spacing.window_margin = egui::Margin::same(SAFE_OUTER);
            // Tipografía 14-17px generoso
            style.text_styles.get_mut(&egui::TextStyle::Body).unwrap().size = 15.5;
            style.text_styles.get_mut(&egui::TextStyle::Heading).unwrap().size = 24.0;
            style.text_styles.get_mut(&egui::TextStyle::Monospace).unwrap().size = 13.5;
            style.text_styles.get_mut(&egui::TextStyle::Small).unwrap().size = 12.0;
            style.text_styles.get_mut(&egui::TextStyle::Button).unwrap().size = 13.5;
            style.spacing.scroll.bar_width = 8.0;
        });
        if (ctx.zoom_factor() - self.zoom).abs() > 0.01 { ctx.set_zoom_factor(self.zoom); }
    }
    fn dark_visuals() -> egui::Visuals {
        let mut v = egui::Visuals::dark();
        v.window_fill = BG_CARBON;
        v.panel_fill = BG_CARBON;
        v.extreme_bg_color = SURFACE;
        v.widgets.noninteractive.bg_fill = SURFACE;
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(0x1A, 0x20, 0x28);
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x1E, 0x26, 0x33);
        v.widgets.active.bg_fill = SURFACE;
        v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_LIGHT);
        v.override_text_color = Some(TEXT_LIGHT);
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_LIGHT);
        v.selection.bg_fill = ACCENT_BLUE.linear_multiply(0.25);
        v.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT_BLUE);
        v.hyperlink_color = ACCENT_BLUE;
        v
    }
    fn light_visuals() -> egui::Visuals {
        let mut v = egui::Visuals::light();
        v.window_fill = BG_LIGHT;
        v.panel_fill = BG_LIGHT;
        v.extreme_bg_color = SURFACE_LIGHT;
        v.widgets.noninteractive.bg_fill = SURFACE_LIGHT;
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(0xE8, 0xEC, 0xEF);
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(0xE1, 0xE6, 0xEB);
        v.override_text_color = Some(TEXT_DARK);
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_DARK);
        v.selection.bg_fill = ACCENT_BLUE.linear_multiply(0.18);
        v.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT_BLUE);
        v.hyperlink_color = ACCENT_BLUE;
        v
    }
}

impl eframe::App for RustMDownApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Tema
        ctx.set_visuals(if self.dark_mode { Self::dark_visuals() } else { Self::light_visuals() });
        self.apply_style(ctx);

        // Adaptabilidad: ancho determina paneles visibles
        let width = ctx.screen_rect().width();
        let is_mobile = width < 700.0;
        let is_tablet = width < 1024.0;
        let show_library = self.show_library && !is_mobile;
        let show_index = self.show_index && !is_tablet && !is_mobile;

        // ── Barra compacta arriba (Regla estructura) ──
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            egui::Frame::none().inner_margin(egui::Margin::symmetric(SAFE_OUTER, 8.0)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Título dominante (jerarquía)
                    ui.heading(egui::RichText::new("RustMDown").size(18.0).strong().color(if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }));
                    ui.add_space(12.0);
                    ui.separator();
                    // Botones acción con etiquetas (accesible)
                    if ui.add(egui::Button::new("Abrir")).on_hover_text("Abrir archivos Markdown").clicked() { self.open_dialog_multi(); }
                    if ui.add(egui::Button::new("Añadir")).on_hover_text("Añadir archivos").clicked() { self.open_dialog_multi(); }
                    if ui.add(egui::Button::new("↻")).on_hover_text("Recargar archivo actual").clicked() { self.reload_current(); }
                    ui.separator();
                    // Zoom con límites
                    ui.label(egui::RichText::new("Zoom").small().color(TEXT_SECONDARY));
                    if ui.small_button("−").on_hover_text("Reducir zoom").clicked() { self.zoom = (self.zoom - 0.1).clamp(0.85, 1.6); }
                    ui.label(egui::RichText::new(format!("{:.0}%", self.zoom*100.0)).small().monospace().color(if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }));
                    if ui.small_button("+").on_hover_text("Aumentar zoom").clicked() { self.zoom = (self.zoom + 0.1).clamp(0.85, 1.6); }
                    ui.separator();
                    ui.checkbox(&mut self.centered, egui::RichText::new("Centrado").small());
                    // Derecha: biblioteca/índice toggles + modo
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode = if self.dark_mode { "☾ Oscuro" } else { "☀ Claro" };
                        if ui.button(mode).on_hover_text("Cambiar tema").clicked() { self.dark_mode = !self.dark_mode; }
                        ui.separator();
                        if !is_mobile {
                            if ui.selectable_label(self.show_library, "Biblioteca").on_hover_text("Mostrar/ocultar biblioteca").clicked() { self.show_library = !self.show_library; }
                        }
                        if !is_tablet {
                            if ui.selectable_label(self.show_index, "Índice").on_hover_text("Mostrar/ocultar índice").clicked() { self.show_index = !self.show_index; }
                        }
                        ui.separator();
                        ui.label(egui::RichText::new(format!("{} archivos", self.tabs.len())).small().color(TEXT_SECONDARY));
                    });
                });
            });
        });

        // ── Pestañas debajo de toolbar ──
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            egui::Frame::none().inner_margin(egui::Margin::symmetric(SAFE_OUTER, 6.0)).show(ui, |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for idx in 0..self.tabs.len() {
                            let title = self.tabs[idx].title();
                            let is_current = idx == self.current;
                            let frame = self.card_frame(is_current);
                            frame.show(ui, |ui| {
                                // Geist Mono para nombres de archivo
                                let rt = egui::RichText::new(title).size(13.0).family(egui::FontFamily::Monospace).color(if is_current { if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK } } else { TEXT_SECONDARY });
                                if ui.selectable_label(is_current, rt).on_hover_text("Cambiar archivo").clicked() { self.current = idx; }
                            });
                            if self.tabs.len() > 1 {
                                let clicked = ui.scope(|ui| {
                                    let mut s = (**ui.style()).clone();
                                    let b = egui::Stroke::new(1.0_f32, if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT });
                                    s.visuals.widgets.inactive.bg_stroke = b;
                                    s.visuals.widgets.inactive.rounding = egui::Rounding::same(RADIUS);
                                    s.visuals.widgets.inactive.bg_fill = if self.dark_mode { SURFACE } else { SURFACE_LIGHT };
                                    s.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT_BLUE);
                                    ui.set_style(s);
                                    ui.add(egui::Button::new(egui::RichText::new("×").size(13.0)).small()).on_hover_text("Cerrar pestaña").clicked()
                                }).inner;
                                if clicked { self.close_tab(idx); break; }
                            }
                            if idx + 1 < self.tabs.len() { ui.separator(); }
                        }
                    });
                });
            });
        });

        // ── Biblioteca izquierda ──
        if show_library {
            egui::SidePanel::left("biblioteca")
                .resizable(true)
                .default_width(240.0)
                .frame(egui::Frame::none()
                    .fill(if self.dark_mode { SURFACE } else { SURFACE_LIGHT })
                    .stroke(egui::Stroke::new(1.0_f32, if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT }))
                    .rounding(egui::Rounding::same(RADIUS))
                    .inner_margin(egui::Margin::symmetric(12.0, 12.0))
                    .outer_margin(egui::Margin{ left: SAFE_OUTER, right: 8.0, top: 8.0, bottom: SAFE_OUTER})
                    .shadow(egui::epaint::Shadow{ extrusion: 8.0, color: if self.dark_mode { egui::Color32::from_black_alpha(25)} else { egui::Color32::from_black_alpha(8)} })
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("📚").size(16.0));
                        ui.heading(egui::RichText::new("Biblioteca").size(14.0).strong().color(if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new("＋").small()).on_hover_text("Añadir archivos").clicked() { self.open_dialog_multi(); }
                        });
                    });
                    ui.add_space(6.0);
                    ui.separator();
                    // Estado vacío
                    if self.tabs.is_empty() {
                        egui::Frame::none().inner_margin(egui::Margin::same(16.0)).show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(20.0);
                                ui.label(egui::RichText::new("Sin archivos").weak().italics());
                                ui.label(egui::RichText::new("Arrastra .md o usa Abrir").small().color(TEXT_SECONDARY));
                                ui.add_space(12.0);
                                if ui.button("📂 Abrir archivos").clicked() { self.open_dialog_multi(); }
                            });
                        });
                    } else {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            for idx in 0..self.tabs.len() {
                                let is_current = idx == self.current;
                                let title = self.tabs[idx].title().clone();
                                // Fix: no transparentar, mantener fondo sólido para evitar ghosting
                                let mut f = self.card_frame(is_current);
                                if !is_current {
                                    // Mantener el frame ya sólido (BG_CARBON/BG_LIGHT) definido en card_frame, sin transparentar
                                }
                                // Fila seleccionada con guía azul sutil
                                let row_frame = if is_current {
                                    egui::Frame::none().fill(if self.dark_mode { egui::Color32::from_rgba_unmultiplied(0x21,0xA8,0xD8, 18)} else { egui::Color32::from_rgba_unmultiplied(0x21,0xA8,0xD8, 12)}).rounding(egui::Rounding::same(RADIUS)).inner_margin(egui::Margin::symmetric(8.0, 6.0)).stroke(egui::Stroke::new(1.0_f32, ACCENT_BLUE.linear_multiply(0.35)))
                                } else { f };
                                row_frame.show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        // Icono archivo + indicador selección
                                        let icon = if is_current { "●" } else { "○" };
                                        ui.label(egui::RichText::new(icon).size(9.0).color(if is_current { ACCENT_BLUE } else { TEXT_MUTED }));
                                        ui.label(egui::RichText::new("📄").size(14.0).color(if is_current { if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }} else { TEXT_SECONDARY }));
                                        // Geist Mono para nombre archivo
                                        let rt = egui::RichText::new(title).size(13.0).family(egui::FontFamily::Monospace).strong().color(if is_current { if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }} else { TEXT_SECONDARY });
                                        let resp = ui.selectable_label(is_current, rt).on_hover_text("Abrir archivo");
                                        if resp.clicked() { self.current = idx; }
                                    });
                                });
                            }
                        });
                    }
                });
        }

        // ── Índice derecha (headings) ──
        if show_index {
            egui::SidePanel::right("indice")
                .resizable(true)
                .default_width(260.0)
                .frame(egui::Frame::none()
                    .fill(if self.dark_mode { SURFACE } else { SURFACE_LIGHT })
                    .stroke(egui::Stroke::new(1.0_f32, if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT }))
                    .rounding(egui::Rounding::same(RADIUS))
                    .inner_margin(egui::Margin::symmetric(12.0, 12.0))
                    .outer_margin(egui::Margin{ left: 8.0, right: SAFE_OUTER, top: 8.0, bottom: SAFE_OUTER})
                    .shadow(egui::epaint::Shadow{ extrusion: 8.0, color: if self.dark_mode { egui::Color32::from_black_alpha(25)} else { egui::Color32::from_black_alpha(8)} })
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("📑").size(16.0));
                        ui.heading(egui::RichText::new("Índice").size(14.0).strong().color(if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }));
                    });
                    ui.add_space(6.0);
                    ui.separator();
                    if let Some(tab) = self.tabs.get(self.current) {
                        let headings = tab.headings();
                        if headings.is_empty() {
                            ui.add_space(16.0);
                            ui.label(egui::RichText::new("Sin encabezados").small().color(TEXT_SECONDARY).italics());
                            ui.label(egui::RichText::new("Usa # Título en Markdown").small().color(TEXT_MUTED));
                        } else {
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 6.0;
                                for (h_idx, (level, text)) in headings.iter().enumerate() {
                                    let level = *level;
                                    let text = text.clone();
                                    let indent = ((level - 1) as f32) * 10.0;
                                    let (icon, icon_color) = match level {
                                        1 => ("●", ACCENT_BLUE),
                                        2 => ("○", ACCENT_BLUE.linear_multiply(0.7)),
                                        3 => ("–", TEXT_SECONDARY),
                                        _ => ("·", TEXT_MUTED),
                                    };
                                    let size = match level { 1 => 13.5, 2 => 13.0, _ => 12.0 };
                                    let weight_color = if level==1 { if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }} else { TEXT_SECONDARY };
                                    let is_h1 = level==1;
                                    egui::Frame::none()
                                        .fill(if is_h1 { if self.dark_mode { egui::Color32::from_rgba_unmultiplied(0x21,0xA8,0xD8, 10)} else { egui::Color32::from_rgba_unmultiplied(0x21,0xA8,0xD8, 8)} } else { if self.dark_mode { BG_CARBON } else { BG_LIGHT } })
                                        .rounding(egui::Rounding::same(6.0))
                                        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.add_space(indent);
                                                ui.label(egui::RichText::new(icon).size(if level==1 {10.0} else {9.0}).color(icon_color));
                                                ui.add_space(2.0);
                                                let mut rt = egui::RichText::new(text.clone()).size(size).color(weight_color);
                                                if is_h1 { rt = rt.strong(); }
                                                let btn = egui::Button::new(rt).frame(false);
                                                let resp = ui.add(btn).on_hover_text("Ir al encabezado — clic para saltar");
                                                if resp.clicked() {
                                                    self.scroll_target = Some(h_idx as f32 * 180.0);
                                                }
                                                if resp.hovered() {
                                                    ui.painter().rect_filled(resp.rect.expand(2.0), egui::Rounding::same(4.0), ACCENT_BLUE.linear_multiply(0.08));
                                                }
                                            });
                                        });
                                }
                            });
                        }
                    }
                });
        }

        if let Some(err) = self.error.clone() {
            egui::TopBottomPanel::top("error").show(ctx, |ui| {
                egui::Frame::none().inner_margin(egui::Margin::symmetric(SAFE_OUTER, 6.0)).show(ui, |ui| {
                    ui.colored_label(egui::Color32::from_rgb(248,81,73), egui::RichText::new(err).size(13.0));
                });
            });
        }

        // ── Documento centrado (protagonista) ──
        egui::CentralPanel::default().frame(egui::Frame::none().outer_margin(egui::Margin::same(0.0))).show(ctx, |ui| {
            if self.tabs.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(40.0);
                        ui.heading(egui::RichText::new("RustMDown").size(28.0).strong().color(if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }));
                        ui.label(egui::RichText::new("Herramienta de lectura técnica").size(14.0).color(TEXT_SECONDARY));
                        ui.add_space(16.0);
                        if ui.button("📂 Abrir Markdown").clicked() { self.open_dialog_multi(); }
                        ui.label(egui::RichText::new("o arrastra archivos .md aquí").small().color(TEXT_MUTED));
                    });
                });
                return;
            }
            // Índice funcional: scroll estimado al heading
            let mut scroll_area = egui::ScrollArea::both().auto_shrink([false;2]);
            if let Some(offset) = self.scroll_target.take() {
                scroll_area = scroll_area.vertical_scroll_offset(offset);
            }
            scroll_area.show(ui, |ui| {
                ui.add_space(SAFE_OUTER);
                let avail = ui.available_width();
                let content_w = if self.centered { (720.0_f32).min(avail - SAFE_OUTER*2.0) } else { avail - SAFE_OUTER*2.0 };
                let outer_pad = if self.centered { ((avail - content_w)/2.0).max(0.0) } else { SAFE_OUTER };
                egui::Frame::none().outer_margin(egui::Margin::symmetric(outer_pad, 0.0)).show(ui, |ui| {
                    ui.set_max_width(content_w);
                    // Título dominante (jerarquía)
                    if let Some(tab) = self.tabs.get(self.current) {
                        let title = tab.title().trim_end_matches(".md").to_string();
                        ui.heading(egui::RichText::new(title).size(26.0).strong().color(if self.dark_mode { TEXT_LIGHT } else { TEXT_DARK }));
                        ui.add_space(4.0);
                        // Metadatos discretos
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("{} caracteres · {} líneas", tab.content.len(), tab.content.lines().count())).small().color(TEXT_SECONDARY));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(if self.dark_mode {"● Oscuro"} else {"○ Claro"}).small().color(TEXT_MUTED));
                            });
                        });
                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(8.0);
                    }
                    self.protagonist_frame().show(ui, |ui| {
                        // Markdown con interlineado generoso
                        ui.style_mut().spacing.item_spacing.y = 14.0;
                        // Evitar HTML ejecutable: CommonMarkViewer ya escapa HTML por defecto
                        let tab = &mut self.tabs[self.current];
                        // Citas con guía azul sutil se logra con stroke lateral custom via Frame? 
                        // El Viewer renderiza blockquote con fondo diferenciado; nuestro surface y ACCENT_BLUE ya dan contraste
                        CommonMarkViewer::new(format!("viewer-{}", self.current))
                            .indentation_spaces(4)
                            .max_image_width(Some(680))
                            .show_alt_text_on_hover(true)
                            .show(ui, &mut tab.cache, &tab.content);
                    });
                });
                ui.add_space(SAFE_OUTER);
            });
        });

        // ── Barra inferior estado (componente) ──
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            egui::Frame::none()
                .fill(if self.dark_mode { SURFACE } else { SURFACE_LIGHT })
                .stroke(egui::Stroke::new(1.0_f32, if self.dark_mode { BORDER_DARK } else { BORDER_LIGHT }))
                .inner_margin(egui::Margin::symmetric(SAFE_OUTER, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(tab) = self.tabs.get(self.current) {
                            ui.label(egui::RichText::new(tab.title()).small().family(egui::FontFamily::Monospace).color(TEXT_SECONDARY));
                            ui.separator();
                            ui.label(egui::RichText::new(format!("{} líneas", tab.content.lines().count())).small().color(TEXT_MUTED));
                            ui.label(egui::RichText::new("·").small().color(TEXT_MUTED));
                            ui.label(egui::RichText::new(format!("Zoom {}%", (self.zoom*100.0) as i32)).small().color(TEXT_MUTED));
                        } else {
                            ui.label(egui::RichText::new("Sin archivo").small().color(TEXT_SECONDARY));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("UTF-8 · Markdown").small().color(TEXT_MUTED));
                            ui.separator();
                            ui.label(egui::RichText::new(if self.dark_mode {"#0D1014"} else {"#F6F8FA"}).small().monospace().color(TEXT_MUTED));
                        });
                    });
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<PathBuf> = env::args().skip(1).map(PathBuf::from).collect();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_maximized(true)
            .with_title("RustMDown")
            .with_icon(eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..]).unwrap_or_default()),
        ..Default::default()
    };
    eframe::run_native("RustMDown", options, Box::new(|cc| {
        setup_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_visuals(RustMDownApp::dark_visuals());
        Box::new(RustMDownApp::new(args))
    }))
}
