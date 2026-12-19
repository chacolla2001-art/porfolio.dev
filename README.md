# porfolio.dev

Portafolio de Pedro Abad Chacolla, hecho en **Rust** sin dependencias: un generador de sitio estático que escribe `dist/`.

## Cómo está organizado
- `src/datos.rs`: todo el contenido (stacks, proyectos, experiencia, habilidades). Para cambiar un texto, se edita aquí.
- `src/vista.rs`: arma el HTML.
- `src/main.rs`: genera `dist/` y, con `servir`, lo sirve en local.
- `assets/estilos.css` y `assets/app.js`: estilos y el poco JavaScript que hay (tema, aparición suave, menú activo).
- `public/`: imágenes, fuentes, `cv.pdf` y favicon; se copian tal cual a `dist/`.

## Cómo usarlo
Requiere [Rust](https://rustup.rs) (en Windows, la toolchain GNU funciona con MinGW-w64).

```bash
cargo run                  # genera dist/
cargo run -- servir 4321   # genera dist/ y lo sirve en http://127.0.0.1:4321
```

## Publicación
`dist/` se sube al repositorio y Vercel lo publica sin compilar (`vercel.json`). Después de cambiar algo: `cargo run`, y luego commit y push de `dist/`.
