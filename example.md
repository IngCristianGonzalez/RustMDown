# RustMDown v1.0.2 — Visor Markdown Multi-archivo

Bienvenido a **RustMDown v1.0.2** (versión comercial 1.0.0.1).

## Novedades v1.0.2
- [x] **Múltiples archivos** .md abiertos simultáneamente
- [x] Pestañas superiores + panel lateral
- [x] Añadir archivos con `➕ Añadir` o `📂 Abrir` (multi-selección)
- [x] Soporte `cargo run -- file1.md file2.md file3.md`
- [x] Doble clic `.desktop` y app nativa sin navegador
- [x] Cierre de pestañas y recarga

## Ejemplo multi-archivo

```bash
rustmdown README.md example.md docs/architecture.md
```

## Ejemplo de código

```rust
fn main() {
    println!("Hola RustMDown v1.0.2!");
}
```

## Tabla

| Comando | Descripción |
|---------|-------------|
| `cargo run -- file1.md file2.md` | Abre varios en pestañas |
| `➕ Añadir` en la app | Añade más .md sin cerrar |

> Visor **solo lectura** — no edita, solo visualiza múltiples archivos.

---

Hecho con Rust + eframe + egui_commonmark.
