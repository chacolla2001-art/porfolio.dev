/** @type {import('tailwindcss').Config} */
// Paleta: azul profundo con un único acento azul y un verde azulado solo para estados.
// Los valores viven como variables CSS (ver src/layouts/Layout.astro) para el tema claro y oscuro.
const color = (name) => `rgb(var(--${name}) / <alpha-value>)`

export default {
	content: ['./src/**/*.{astro,html,js,jsx,md,mdx,svelte,ts,tsx,vue}'],
	darkMode: 'class',
	theme: {
		extend: {
			colors: {
				fondo: color('fondo'),
				panel: color('panel'),
				linea: color('linea'),
				tinta: color('tinta'),
				suave: color('suave'),
				acento: color('acento'),
				verde: color('verde'),
			},
		},
	},
	plugins: [],
}
