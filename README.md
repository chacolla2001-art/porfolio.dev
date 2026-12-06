# Portafolio de Pedro Chacolla

Sitio personal: https://porfolio-dev-amber.vercel.app

Hecho con Astro y Tailwind CSS. Contenido tomado del CV vigente: experiencia, 12 proyectos con demo y código, habilidades, formación y certificaciones. Tema oscuro y claro, con una paleta de azul profundo y un solo color de acento.

## Cómo editarlo
- `src/components/Experience.astro`, `Projects.astro`, `Skills.astro` y `Education.astro` tienen los datos al inicio de cada archivo.
- Los colores están en `src/layouts/Layout.astro` (variables CSS) y se usan en Tailwind con los nombres `fondo`, `panel`, `linea`, `tinta`, `suave`, `acento` y `verde`.
- `public/cv.pdf` es el CV que descarga el botón «Descargar CV».

## Comandos
```bash
pnpm install
pnpm dev       # http://localhost:4321
pnpm build     # revisa tipos y genera dist/
```

Cada push a `main` se despliega solo en Vercel.
