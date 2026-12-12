# RustMDown v1.0.2 — Visor Markdown Nativo

Visor de Markdown **app propia tipo editor**, sin navegador.

## Novedades v1.0.2 (multi-archivo)
- ✅ Abrir **múltiples** `.md` a la vez (pestañas superiores)
- ✅ Panel lateral con lista de archivos abiertos
- ✅ Botones `📂 Abrir` / `➕ Añadir` con diálogo multi-selección (`rfd`)
- ✅ Selección y cierre de pestañas (`×`)
- ✅ Soporte para arrastrar varios archivos: `rustmdown file1.md file2.md file3.md`
- ✅ Recarga individual, sin navegador

## v1.0.1
- Ventana nativa `eframe` + `egui_commonmark`, tema oscuro

## Uso

```bash
# Un archivo
cargo run -- /ruta/a/archivo.md
./target/debug/rustmdown /ruta/a/archivo.md

# Varios archivos (nuevo v1.0.2)
cargo run -- file1.md file2.md docs/architecture.md
./target/debug/rustmdown file1.md file2.md

# Sin argumentos -> example.md o botón Abrir
cargo run
```

Doble clic en `.md` abre RustMDown (`.desktop` instalado).

## Compilar
```bash
cargo build          # debug
cargo build --release # release
```

## Desktop
- Launcher: `~/.local/share/applications/rustmdown.desktop`
- Binario: `~/.local/bin/rustmdown`
