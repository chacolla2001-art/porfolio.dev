//! Construcción del HTML. Sin plantillas ni dependencias: texto con `format!`.
//! Cada página se genera en los dos idiomas (`Idioma`).

use crate::datos::*;
use crate::logos;
use crate::qa;
use std::fmt::Write;

/// Elige entre español e inglés para un texto de la interfaz.
fn x(l: Idioma, es: &'static str, en: &'static str) -> &'static str {
    match l {
        Idioma::Es => es,
        Idioma::En => en,
    }
}

/// Escapa texto para HTML.
fn e(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// Iconos de trazo (Tabler), 24x24.
fn icono(nombre: &str, clase: &str) -> String {
    let cuerpo = match nombre {
        "maletin" => r#"<path d="M3 7m0 2a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v9a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2z"/><path d="M8 7v-2a2 2 0 0 1 2 -2h4a2 2 0 0 1 2 2v2"/><path d="M12 12l0 .01"/><path d="M3 13a20 20 0 0 0 18 0"/>"#,
        "codigo" => r#"<path d="M7 8l-4 4l4 4"/><path d="M17 8l4 4l-4 4"/><path d="M14 4l-4 16"/>"#,
        "perfil" => r#"<path d="M8 7a4 4 0 1 0 8 0a4 4 0 0 0 -8 0"/><path d="M6 21v-2a4 4 0 0 1 4 -4h4"/><path d="M15 19l2 2l4 -4"/>"#,
        "correo" => r#"<path d="M12 18h-7a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v7.5"/><path d="M3 6l9 6l9 -6"/><path d="M15 18h6"/><path d="M18 15l3 3l-3 3"/>"#,
        "linkedin" => r#"<path d="M4 4m0 2a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2z"/><path d="M8 11l0 5"/><path d="M8 8l0 .01"/><path d="M12 16l0 -5"/><path d="M16 16v-3a2 2 0 0 0 -4 0"/>"#,
        "github" => r#"<path d="M9 19c-4.3 1.4 -4.3 -2.5 -6 -3m12 5v-3.5c0 -1 .1 -1.4 -.5 -2c2.8 -.3 5.5 -1.4 5.5 -6a4.6 4.6 0 0 0 -1.3 -3.2a4.2 4.2 0 0 0 -.1 -3.2s-1.1 -.3 -3.5 1.3a12.3 12.3 0 0 0 -6.2 0c-2.4 -1.6 -3.5 -1.3 -3.5 -1.3a4.2 4.2 0 0 0 -.1 3.2a4.6 4.6 0 0 0 -1.3 3.2c0 4.6 2.7 5.7 5.5 6c-.6 .6 -.6 1.2 -.5 2v3.5"/>"#,
        "enlace" => r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#,
        "capas" => r#"<path d="M12 4l-8 4l8 4l8 -4l-8 -4"/><path d="M4 12l8 4l8 -4"/><path d="M4 16l8 4l8 -4"/>"#,
        "sol" => r#"<path d="M12 12m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0"/><path d="M3 12h1m8 -9v1m8 8h1m-9 8v1m-6.4 -15.4l.7 .7m12.1 -.7l-.7 .7m0 11.4l.7 .7m-12.1 -.7l-.7 .7"/>"#,
        "luna" => r#"<path d="M12 3c.132 0 .263 0 .393 0a7.5 7.5 0 0 0 7.92 12.446a9 9 0 1 1 -8.313 -12.454z"/>"#,
        "flecha" => r#"<path d="M6 9l6 6l6 -6"/>"#,
        "servidor" => r#"<path d="M3 4m0 3a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v2a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3z"/><path d="M3 13m0 3a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v2a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3z"/><path d="M7 8l0 .01"/><path d="M7 17l0 .01"/>"#,
        "base" => r#"<path d="M4 6a8 3 0 1 0 16 0a8 3 0 1 0 -16 0"/><path d="M4 6v6a8 3 0 0 0 16 0v-6"/><path d="M4 12v6a8 3 0 0 0 16 0v-6"/>"#,
        "nube" => r#"<path d="M7 18a4.6 4.6 0 0 1 0 -9a5 5 0 0 1 9.9 -1a3.5 3.5 0 0 1 .5 7z"/>"#,
        "birrete" => r#"<path d="M22 9l-10 -5l-10 5l10 5l10 -5z"/><path d="M6 11v5c0 1.5 3 3 6 3s6 -1.5 6 -3v-5"/>"#,
        "medalla" => r#"<path d="M12 12m-6 0a6 6 0 1 0 12 0a6 6 0 1 0 -12 0"/><path d="M8.2 13.9l-1.2 7.1l5 -3l5 3l-1.2 -7.1"/>"#,
        "globo" => r#"<path d="M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M3.6 9h16.8"/><path d="M3.6 15h16.8"/><path d="M11.5 3a17 17 0 0 0 0 18"/><path d="M12.5 3a17 17 0 0 1 0 18"/>"#,
        "chispa" => r#"<path d="M16 18a2 2 0 0 1 2 2a2 2 0 0 1 2 -2a2 2 0 0 1 -2 -2a2 2 0 0 1 -2 2z"/><path d="M16 6a2 2 0 0 1 2 2a2 2 0 0 1 2 -2a2 2 0 0 1 -2 -2a2 2 0 0 1 -2 2z"/><path d="M9 18a6 6 0 0 1 6 -6a6 6 0 0 1 -6 -6a6 6 0 0 1 -6 6a6 6 0 0 1 6 6z"/>"#,
        "cubo" => r#"<path d="M12 3l8 4.5v9l-8 4.5l-8 -4.5v-9l8 -4.5"/><path d="M12 12l8 -4.5"/><path d="M12 12v9"/><path d="M12 12l-8 -4.5"/>"#,
        "verificar" => r#"<path d="M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M9 12l2 2l4 -4"/>"#,
        "intercambio" => r#"<path d="M7 10h14l-4 -4"/><path d="M17 14h-14l4 4"/>"#,
        "rayo" => r#"<path d="M13 3l0 7l6 0l-8 11l0 -7l-6 0l8 -11"/>"#,
        "ciclo" => r#"<path d="M20 11a8.1 8.1 0 0 0 -15.5 -2m-.5 -4v4h4"/><path d="M4 13a8.1 8.1 0 0 0 15.5 2m.5 4v-4h-4"/>"#,
        "imagen" => r#"<path d="M15 8h.01"/><path d="M3 6a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v12a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3v-12z"/><path d="M3 16l5 -5c.928 -.893 2.072 -.893 3 0l5 5"/><path d="M14 14l1 -1c.928 -.893 2.072 -.893 3 0l3 3"/>"#,
        "candado" => r#"<path d="M5 13a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-6z"/><path d="M11 16a1 1 0 1 0 2 0a1 1 0 0 0 -2 0"/><path d="M8 11v-4a4 4 0 1 1 8 0v4"/>"#,
        "sistema" => r#"<path d="M3 5a1 1 0 0 1 1 -1h16a1 1 0 0 1 1 1v10a1 1 0 0 1 -1 1h-16a1 1 0 0 1 -1 -1v-10z"/><path d="M7 20h10"/><path d="M9 16v4"/><path d="M15 16v4"/>"#,
        _ => "",
    };
    format!(
        r#"<svg class="{clase}" width="24" height="24" viewBox="0 0 24 24" stroke-width="2" stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{cuerpo}</svg>"#
    )
}

/// Logo de una tecnología: referencia a un símbolo del sprite que lleva cada página.
fn logo(nombre: &str, clase: &str) -> String {
    format!(r##"<svg class="{clase}" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><use href="#l-{nombre}"/></svg>"##)
}

/// Logo de una tecnología por el nombre que se ve en la página. Si no tiene logo propio y se
/// pide `con_generico`, usa un icono genérico; si tampoco hay, devuelve vacío.
fn logo_de(tecnologia: &str, clase: &str, con_generico: bool) -> String {
    if let Some(n) = logos::de(tecnologia) {
        return logo(n, clase);
    }
    if con_generico {
        if let Some(g) = logos::generico(tecnologia) {
            return icono(g, &format!("{clase} g"));
        }
    }
    String::new()
}

/// Sprite con solo los logos que usa la página (se detectan en el HTML ya armado).
fn sprite(html: &str) -> String {
    let marca = "href=\"#l-";
    let mut usados: Vec<&str> = Vec::new();
    let mut resto = html;
    while let Some(i) = resto.find(marca) {
        resto = &resto[i + marca.len()..];
        if let Some(f) = resto.find('"') {
            if !usados.contains(&&resto[..f]) {
                usados.push(&resto[..f]);
            }
        }
    }
    let mut o = String::from(r#"<svg class="sprite" aria-hidden="true" focusable="false"><defs>"#);
    for n in usados {
        if let Some(d) = logos::trazo(n) {
            let _ = write!(o, r#"<symbol id="l-{n}" viewBox="0 0 24 24"><path d="{d}"/></symbol>"#);
        }
    }
    o.push_str("</defs></svg>");
    o
}

/// Bloque que se despliega con animación. `tag` es "h3" (encabezado de sección) o "div".
fn desplegable(tag: &str, clase: &str, titulo: &str, cuerpo: &str, abierto: bool) -> String {
    let (ab, estado) = if abierto { (" abierto", "true") } else { ("", "false") };
    format!(
        r#"<div class="desp{ab} {clase}"><{tag} class="desp-h"><button type="button" class="desp-cab" aria-expanded="{estado}">{titulo}{}</button></{tag}><div class="desp-cuerpo"><div class="desp-int">{cuerpo}</div></div></div>"#,
        icono("flecha", "flecha")
    )
}

fn etiquetas_n(lista: &[&str], n: usize) -> String {
    etiquetas(&lista[..lista.len().min(n)])
}

fn etiquetas(lista: &[&str]) -> String {
    let mut o = String::from(r#"<ul class="etiquetas">"#);
    for t in lista {
        let _ = write!(o, "<li>{}{}</li>", logo_de(t, "lg", false), e(t));
    }
    o.push_str("</ul>");
    o
}

fn externo(href: &str) -> bool {
    href.starts_with("http")
}

fn boton(href: &str, texto: &str, icon: &str, principal: bool) -> String {
    let clase = if principal { "boton principal" } else { "boton" };
    let ext = if externo(href) { r#" target="_blank" rel="noopener noreferrer""# } else { "" };
    format!(r#"<a class="{clase}" href="{}"{ext}>{}{}</a>"#, e(href), icono(icon, "ico"), e(texto))
}

fn pastilla(href: &str, texto: &str, icon: Option<&str>) -> String {
    let ico = icon.map(|i| icono(i, "ico")).unwrap_or_default();
    let ext = if externo(href) { r#" target="_blank" rel="noopener noreferrer""# } else { "" };
    format!(r#"<a class="pastilla" href="{}"{ext}>{ico}{}</a>"#, e(href), e(texto))
}

fn estado(l: Idioma, est: Estado) -> String {
    let clase = if est == Estado::EnUso { "estado en-uso" } else { "estado construccion" };
    format!(r#"<span class="{clase}">{}</span>"#, est.etiqueta(l))
}

fn nivel_texto(l: Idioma, n: u8) -> &'static str {
    match (n, l) {
        (0, Idioma::Es) => "Por empezar",
        (0, Idioma::En) => "Not started",
        (1, Idioma::Es) => "Básico",
        (1, Idioma::En) => "Basic",
        (2, Idioma::Es) => "En desarrollo",
        (2, Idioma::En) => "Developing",
        (3, Idioma::Es) => "Intermedio",
        (3, Idioma::En) => "Intermediate",
        (4, Idioma::Es) => "Avanzado",
        (4, Idioma::En) => "Advanced",
        (_, Idioma::Es) => "Experto",
        (_, Idioma::En) => "Expert",
    }
}

/// Medidor de 5 segmentos que se llena al aparecer. El nivel sale de la evidencia: proyectos publicados.
fn medidor(l: Idioma, nivel: u8, publicados: usize) -> String {
    let mut segs = String::new();
    for i in 0..5u8 {
        let clase = if i < nivel { "seg on" } else { "seg" };
        let _ = write!(segs, r#"<span class="{clase}" style="--i:{i}"></span>"#);
    }
    let evidencia = match (publicados, l) {
        (0, Idioma::Es) => "aún sin proyectos publicados".to_string(),
        (0, Idioma::En) => "no published projects yet".to_string(),
        (1, Idioma::Es) => "1 proyecto publicado".to_string(),
        (1, Idioma::En) => "1 published project".to_string(),
        (n, Idioma::Es) => format!("{n} proyectos publicados"),
        (n, Idioma::En) => format!("{n} published projects"),
    };
    format!(
        r#"<div class="nivel" role="img" aria-label="{}: {} ({}/5), {}"><div class="segs">{segs}</div><p><b>{}</b> · <span class="suave">{evidencia}</span></p></div>"#,
        x(l, "Nivel", "Level"),
        nivel_texto(l, nivel),
        nivel,
        evidencia,
        nivel_texto(l, nivel)
    )
}

fn nombre_stack(l: Idioma, n: usize) -> String {
    let s = &STACKS[n - 1];
    format!("{} · {}", s.numero, s.nombre.g(l))
}

// ---------- Piezas comunes ----------

/// (id, nombre en español, nombre en inglés, color de muestra). Los valores están en estilos.css.
const PALETAS: [(&str, &str, &str, &str); 6] = [
    ("indigo", "Índigo", "Indigo", "#4f7cf0"),
    ("esmeralda", "Esmeralda", "Emerald", "#14a89a"),
    ("violeta", "Violeta", "Violet", "#8b5cf6"),
    ("terracota", "Terracota", "Terracotta", "#e0651f"),
    ("lima", "Lima", "Lime", "#84cc16"),
    ("rosa", "Rosa", "Rose", "#e0407f"),
];

fn cabecera(l: Idioma, ruta_otra: &str) -> String {
    let base = l.inicio();
    let items = [
        (x(l, "Enfoque", "Focus"), "focus", "focus"),
        (x(l, "Proyectos", "Projects"), "featured", "featured projects"),
        ("QA", "qa", "qa"),
        (x(l, "Experiencia", "Experience"), "experience", "experience customer-service"),
        (x(l, "Habilidades", "Skills"), "skills", "skills"),
        (x(l, "Formación", "Education"), "education", "education"),
        (x(l, "Contacto", "Contact"), "contact", "contact"),
    ];
    let mut o = String::from(r#"<header class="cab"><nav aria-label=""#);
    o.push_str(x(l, "Secciones", "Sections"));
    o.push_str(r#"">"#);
    for (t, h, s) in items {
        let _ = write!(o, r##"<a href="{base}#{h}" data-sec="{s}">{t}</a>"##);
    }
    let otro = l.otro();
    let _ = write!(
        o,
        r#"<a class="idioma" href="{ruta_otra}" hreflang="{}" lang="{}" aria-label="{}">{}</a>"#,
        otro.codigo(),
        otro.codigo(),
        x(l, "Read this page in English", "Leer esta página en español"),
        otro.siglas()
    );
    // Un botón para el modo (día → noche → auto) y otro para la paleta: cada pulsación pasa a la siguiente y vuelve al inicio.
    let _ = write!(
        o,
        r#"<button id="modo-btn" class="ctl" type="button" data-n-light="{}" data-n-dark="{}" data-n-system="{}"><span class="t-claro">{}</span><span class="t-oscuro">{}</span><span class="t-auto">{}</span></button>"#,
        x(l, "Modo: día. Pulsa para cambiar", "Mode: day. Click to change"),
        x(l, "Modo: noche. Pulsa para cambiar", "Mode: night. Click to change"),
        x(l, "Modo: automático. Pulsa para cambiar", "Mode: auto. Click to change"),
        icono("sol", "ico"),
        icono("luna", "ico"),
        icono("sistema", "ico"),
    );
    let lista: Vec<String> = PALETAS.iter().map(|(id, es, en, _)| format!("{id}:{}", x(l, es, en))).collect();
    let _ = write!(
        o,
        r#"<button id="paleta-btn" class="ctl" type="button" data-paletas="{}" data-pre="{}"><span class="muestra-act" aria-hidden="true"></span></button></nav></header>"#,
        lista.join(","),
        x(l, "Paleta", "Palette"),
    );
    o
}

fn pie(l: Idioma) -> String {
    format!(
        r#"<footer class="contenedor pie-pagina"><span>&copy; 2026 Pedro Abad Chacolla Espinoza. La Paz, Bolivia. {}</span><ul><li><a href="mailto:{CORREO}">{CORREO}</a></li><li><a href="{LINKEDIN}">LinkedIn</a></li><li><a href="{GITHUB}">GitHub</a></li></ul></footer>"#,
        x(l, "Sitio generado con Rust.", "Site generated with Rust.")
    )
}

struct Meta<'a> {
    titulo: String,
    descripcion: String,
    ruta_es: String,
    ruta_en: String,
    imagen: &'a str,
}

fn documento(l: Idioma, m: &Meta, ruta_otra: &str, cuerpo: &str) -> String {
    let propia = if l == Idioma::Es { &m.ruta_es } else { &m.ruta_en };
    format!(
        r##"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{titulo}</title>
<meta name="description" content="{desc}">
<meta name="theme-color" content="#0a0f1f">
<link rel="canonical" href="{sitio}{propia}">
<link rel="alternate" hreflang="en" href="{sitio}{ruta_en}">
<link rel="alternate" hreflang="es" href="{sitio}{ruta_es}">
<link rel="alternate" hreflang="x-default" href="{sitio}{ruta_es}">
<meta property="og:type" content="website">
<meta property="og:title" content="{titulo}">
<meta property="og:description" content="{desc}">
<meta property="og:image" content="{sitio}{imagen}">
<link rel="icon" type="image/svg+xml" href="/favicon.svg">
<link rel="preload" href="/fuentes/onest-latin-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/estilos.css">
<script>
(function () {{
  document.documentElement.classList.add("js");
  var t = localStorage.getItem("theme") || "dark";
  var oscuro = t === "dark" || (t === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.classList.toggle("dark", oscuro);
  document.documentElement.dataset.tema = t;
  document.documentElement.dataset.paleta = localStorage.getItem("palette") || "indigo";
}})();
</script>
</head>
<body>
{sprite}
{cab}
<main>
{cuerpo}
</main>
{pie}
<script src="/app.js" defer></script>
</body>
</html>
"##,
        lang = l.codigo(),
        titulo = e(&m.titulo),
        desc = e(&m.descripcion),
        sitio = SITIO,
        propia = propia,
        ruta_en = m.ruta_en,
        ruta_es = m.ruta_es,
        imagen = m.imagen,
        sprite = sprite(cuerpo),
        cab = cabecera(l, ruta_otra),
        pie = pie(l),
    )
}

// ---------- Inicio ----------

fn hero(l: Idioma) -> String {
    let p = &PROYECTOS[PRINCIPAL];
    let mut o = String::from(r#"<section class="contenedor hero"><div class="hero-grid"><div data-anim>"#);
    let _ = write!(
        o,
        r#"<div class="perfil"><img src="/me.jpg" alt="Pedro Chacolla" width="64" height="64"><span class="insignia"><span class="punto"></span>{}</span></div>
<p class="sobre">{}</p>
<h1>Pedro Abad Chacolla</h1>
<p class="lead">{}</p>
<nav class="acciones" aria-label="{}">"#,
        x(l, "Disponible para trabajar", "Available for work"),
        x(l, "Full stack junior y QA · La Paz, Bolivia", "Junior full stack & QA · La Paz, Bolivia"),
        x(
            l,
            "Desarrollo soluciones tecnológicas y cuido su calidad. Soy egresado de Ingeniería de Sistemas, me gusta trabajar en equipo y aprendo rápido cosas nuevas. Tengo experiencia atendiendo personas y sé escuchar lo que necesitan. Busco un equipo donde aportar en desarrollo y QA, y seguir creciendo.",
            "I build technology solutions and look after their quality. I am a Systems Engineering graduate, I enjoy teamwork and I pick up new things quickly. I have experience serving people and I know how to listen to what they need. I am looking for a team where I can contribute to development and QA, and keep growing."
        ),
        x(l, "Contacto y enlaces", "Contact and links"),
    );
    let _ = write!(
        o,
        r#"<a class="boton principal redondo" href="/CV_PedroChacollaSistemas.pdf" target="_blank" rel="noopener">{}</a>"#,
        x(l, "Descargar CV", "Download CV")
    );
    o.push_str(&pastilla(&format!("mailto:{CORREO}"), x(l, "Escríbeme", "Email me"), Some("correo")));
    o.push_str(&pastilla(LINKEDIN, "LinkedIn", Some("linkedin")));
    o.push_str(&pastilla(GITHUB, "GitHub", Some("github")));
    let _ = write!(
        o,
        r#"</nav><dl class="datos"><div><dt>3</dt><dd>{}</dd></div><div><dt>2019</dt><dd>{}</dd></div><div><dt>ES · EN</dt><dd>{}</dd></div></dl></div>"#,
        x(l, "aplicaciones publicadas", "applications online"),
        x(l, "atendiendo personas desde", "working with people since"),
        x(l, "español nativo · inglés intermedio", "Spanish native · English intermediate"),
    );
    let _ = write!(
        o,
        r##"<a href="{}" class="tarjeta-hero" data-anim aria-label="{}"><p class="sobre-chico">{}</p><div class="marco"><div class="recorte"><img src="{}" alt="{}" width="390" height="760"></div><div class="pie"><p class="nombre">EncomiendaSegura</p><p class="suave">{}</p><p class="ver">{}</p></div></div></a>"##,
        l.proyecto(p.slug),
        x(l, "Ver el proyecto destacado: EncomiendaSegura", "See the featured project: EncomiendaSegura"),
        x(l, "Proyecto más reciente", "Latest project"),
        p.imagen_movil.unwrap_or(""),
        x(l, "Vista del cliente en EncomiendaSegura: código para recoger un paquete", "Customer view in EncomiendaSegura: pickup code for a package"),
        x(l, "Control de paquetes para La Paz y El Alto", "Package control for La Paz and El Alto"),
        x(l, "Ver el caso →", "See the case →"),
    );
    let _ = write!(
        o,
        r##"</div><a class="seguir" href="#focus">{}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6l6 -6"/></svg></a></section>"##,
        x(l, "Desliza para ver el recorrido", "Scroll to take the tour")
    );
    o
}

/// Logos de las tecnologías de un stack, sin repetir, sacados de sus capas.
fn logos_stack(s: &Stack, l: Idioma) -> String {
    let mut vistos: Vec<&str> = Vec::new();
    let mut o = format!(r#"<ul class="logos" aria-label="{}">"#, x(l, "Tecnologías", "Technologies"));
    for (_, tec) in s.capas {
        for parte in tec.g(l).split(" · ") {
            if let Some(n) = logos::de(parte) {
                if vistos.contains(&n) {
                    continue;
                }
                vistos.push(n);
                let nombre = parte.split(" (").next().unwrap_or(parte);
                let _ = write!(o, r#"<li title="{0}">{1}<span class="solo-lector">{0}</span></li>"#, e(nombre), logo(n, "lg"));
            }
        }
    }
    o.push_str("</ul>");
    o
}

fn enfoque(l: Idioma) -> String {
    let mut o = format!(
        r#"<section id="focus" class="seccion col"><h2 class="titulo" data-anim>{}{}</h2>"#,
        icono("capas", "ico-t"),
        x(l, "Enfoque profesional", "Professional focus")
    );
    let _ = write!(o, r#"<h3 class="grupo" data-anim><span>Full stacks</span><span class="regla"></span></h3><div class="rejilla-3">"#);
    for s in STACKS {
        let publicados = s.proyectos.iter().filter(|p| p.url.is_some()).count();
        let mut capas = String::from(r#"<dl class="capas">"#);
        for (i, (capa, tec)) in s.capas.iter().enumerate() {
            let ic = ["sistema", "servidor", "base"][i];
            let _ = write!(capas, "<div><dt>{}{}</dt><dd>{}</dd></div>", icono(ic, "ico-s"), e(capa.g(l)), e(tec.g(l)));
        }
        capas.push_str("</dl>");
        let _ = write!(
            o,
            r#"<article class="stack" data-anim><div class="stack-cab"><span class="num">{}</span>{}</div><h4>{}</h4>{}{}"#,
            s.numero,
            estado(l, s.estado),
            e(s.nombre.g(l)),
            logos_stack(s, l),
            medidor(l, s.nivel, publicados)
        );
        let _ = write!(o, r#"<p class="proy-cab">{} {}</p><ol class="proy-stack">"#, s.proyectos.len(), x(l, "proyectos", "projects"));
        for p in s.proyectos {
            let nombre = match p.url {
                Some(u) => {
                    let (href, ext) = if externo(u) { (u.to_string(), r#" target="_blank" rel="noopener noreferrer""#) } else { (l.proyecto(u), "") };
                    format!(r#"<a href="{}"{ext}>{}</a>"#, e(&href), e(p.nombre.g(l)))
                }
                None => format!("<span>{}</span>", e(p.nombre.g(l))),
            };
            let clase = if p.url.is_some() { "hecho" } else { "pendiente" };
            let _ = write!(o, r#"<li class="{clase}">{nombre}<small>{}</small></li>"#, e(p.detalle.g(l)));
        }
        o.push_str("</ol>");
        let mut det = format!(r#"{capas}<p class="motivo">{}</p>"#, e(s.motivo.g(l)));
        if let Some(sig) = s.siguiente {
            let _ = write!(det, r#"<p class="siguiente"><b>{}</b> {}</p>"#, x(l, "Siguiente paso:", "Next step:"), e(sig.g(l)));
        }
        o.push_str(&desplegable("div", "chico-d", x(l, "Detalle", "Details"), &det, false));
        o.push_str("</article>");
    }
    let _ = write!(
        o,
        r#"</div><h3 class="grupo" data-anim><span>{}</span><span class="regla"></span></h3><div class="rejilla-3">"#,
        x(l, "Gestores de bases de datos", "Database systems")
    );
    for b in BASES {
        let publicados = PROYECTOS.iter().filter(|p| p.etiquetas.iter().any(|t| t.starts_with(b.nombre))).count();
        let _ = write!(o, r#"<article class="stack" data-anim><div class="stack-cab"><h4 class="sin-margen">{}{}</h4>{}</div>{}"#, logo_de(b.nombre, "lg", true), e(b.nombre), estado(l, b.estado), medidor(l, b.nivel, publicados));
        let mut det = format!(r#"<p class="motivo">{}</p><p class="evidencia">{}</p>"#, e(b.motivo.g(l)), e(b.evidencia.g(l)));
        if let Some(sig) = b.siguiente {
            let _ = write!(det, r#"<p class="siguiente"><b>{}</b> {}</p>"#, x(l, "Siguiente paso:", "Next step:"), e(sig.g(l)));
        }
        o.push_str(&desplegable("div", "chico-d", x(l, "Detalle", "Details"), &det, false));
        o.push_str("</article>");
    }
    let _ = write!(
        o,
        r#"</div><p class="nota" data-anim>{} {} <a href="https://survey.stackoverflow.co/2025/technology/" target="_blank" rel="noopener noreferrer">Stack Overflow Developer Survey 2025</a></p></section>"#,
        e(OTRAS_BASES.g(l)),
        x(l, "Fuente de la elección:", "Source for the choice:"),
    );
    o
}

fn destacado(l: Idioma) -> String {
    let p = &PROYECTOS[PRINCIPAL];
    let mut o = String::from(r#"<section id="featured" class="contenedor seccion">"#);
    let _ = write!(
        o,
        r#"<p class="sobre" data-anim>{}</p><h2 class="titulo plano" data-anim>{}</h2><p class="sub" data-anim>{}</p>"#,
        x(l, "Proyecto destacado · diciembre 2026", "Featured project · December 2026"),
        e(p.titulo.g(l)),
        e(p.contexto.g(l))
    );
    let _ = write!(
        o,
        r#"<div class="caso" data-anim><div class="capturas"><figure class="captura"><img src="{}" alt="{}" width="2000" height="1280" loading="lazy"></figure><figure class="captura movil"><img src="{}" alt="{}" width="780" height="1520" loading="lazy"></figure></div>"#,
        p.imagen.unwrap_or(""),
        x(l, "Panel de la paquetería con la lista de paquetes pendientes", "Staff panel with the list of pending packages"),
        p.imagen_movil.unwrap_or(""),
        x(l, "Vista del cliente en el celular, con el código para recoger su paquete", "Customer view on a phone, with the pickup code for their package"),
    );
    let mut bloques = String::from(r#"<div class="bloques">"#);
    for (t, tx) in p.bloques {
        let _ = write!(bloques, "<div><h3>{}</h3><p>{}</p></div>", e(t.g(l)), e(tx.g(l)));
    }
    bloques.push_str("</div>");
    o.push_str(&desplegable("div", "chico-d", x(l, "El problema, qué hace y cómo está hecho", "The problem, what it does and how it is built"), &bloques, false));
    let _ = write!(
        o,
        r#"<div class="fila-acciones">{}{}{}</div></div></section>"#,
        etiquetas(p.etiquetas),
        boton(&l.proyecto(p.slug), x(l, "Ver el caso completo", "Full case study"), "codigo", true),
        boton(p.demo, x(l, "Abrir la app", "Open the app"), "enlace", false),
    );
    o
}

fn tarjeta_proyecto(l: Idioma, p: &Proyecto) -> String {
    let ruta = l.proyecto(p.slug);
    let mut botones = boton(&ruta, x(l, "Detalles", "Details"), "codigo", true);
    botones.push_str(&boton(p.demo, "Demo", "enlace", false));
    if let Some(r) = p.repo {
        botones.push_str(&boton(&format!("{GH}{r}"), x(l, "Código", "Code"), "github", false));
    }
    format!(
        r#"<article class="proy" data-anim><a class="miniatura" href="{ruta}" aria-label="{}"><img alt="{}" src="{}" width="640" height="400" loading="lazy"></a><div class="cuerpo"><div class="cab-proy"><h4><span class="color" style="background:{}" aria-hidden="true"></span><a href="{ruta}">{}</a></h4><span class="fecha">{}</span></div><p class="desc">{}</p>{}<div class="botones">{botones}</div></div></article>"#,
        e(p.titulo.g(l)),
        e(&format!("{} — {}", p.titulo.g(l), x(l, "panel", "dashboard"))),
        e(p.imagen.unwrap_or("")),
        p.color,
        e(p.titulo.g(l)),
        e(p.periodo.g(l)),
        e(p.descripcion.g(l)),
        etiquetas_n(p.etiquetas, 3),
    )
}

fn proyectos(l: Idioma) -> String {
    let destacados: Vec<&Proyecto> = PROYECTOS.iter().enumerate().filter(|(i, p)| *i != PRINCIPAL && p.destacado).map(|(_, p)| p).collect();
    let resto: Vec<&Proyecto> = PROYECTOS.iter().enumerate().filter(|(i, p)| *i != PRINCIPAL && !p.destacado).map(|(_, p)| p).collect();
    let mut o = String::from(r#"<section id="projects" class="contenedor seccion">"#);
    let _ = write!(
        o,
        r#"<h2 class="titulo" data-anim>{}{}</h2><p class="sub" data-anim>{}</p>"#,
        icono("codigo", "ico-t"),
        x(l, "Proyectos personales", "Personal projects"),
        x(
            l,
            "Dos aplicaciones más, publicadas en Vercel, con código en GitHub.",
            "Two more applications, deployed on Vercel, with code on GitHub."
        ),
    );
    let _ = write!(o, r#"<h3 class="grupo" data-anim><span>{}</span><span class="regla"></span></h3><div class="rejilla-2">"#, x(l, "Destacados", "Highlights"));
    for p in destacados {
        o.push_str(&tarjeta_proyecto(l, p));
    }
    o.push_str("</div>");
    let mut lista = String::from(r#"<ul class="lista">"#);
    for p in resto.iter() {
        let ruta = l.proyecto(p.slug);
        let mut botones = boton(&ruta, x(l, "Detalles", "Details"), "codigo", true);
        botones.push_str(&boton(p.demo, "Demo", "enlace", false));
        if let Some(r) = p.repo {
            botones.push_str(&boton(&format!("{GH}{r}"), x(l, "Código", "Code"), "github", false));
        }
        let _ = write!(
            lista,
            r#"<li class="fila-proy"><div><h4><span class="color" style="background:{}" aria-hidden="true"></span><a href="{ruta}">{}</a> <span class="fecha">{}</span></h4><p class="desc chico">{}</p>{}</div><div class="botones">{botones}</div></li>"#,
            p.color,
            e(p.titulo.g(l)),
            e(p.periodo.g(l)),
            e(p.descripcion.g(l)),
            etiquetas(p.etiquetas),
        );
    }
    let _ = write!(
        lista,
        r#"</ul><p class="nota">{}</p>"#,
        x(
            l,
            "Cada demo muestra un usuario de prueba. Las empresas y personas de los datos de ejemplo son ficticias.",
            "Each demo shows a test user. The companies and people in the sample data are fictional."
        )
    );
    let titulo = format!("<span>{} <span class=\"cuenta\">({})</span></span>", x(l, "Más proyectos", "More projects"), resto.len());
    if !resto.is_empty() {
        o.push_str(&desplegable("h3", "grande-d", &titulo, &lista, false));
    }
    o.push_str("</section>");
    o
}

// ---------- Recorrido (scrollytelling) ----------
// La portada se lee como una historia en capítulos: qué hago, lo que construí, dónde lo apliqué,
// con qué trabajo, mi base y contacto. Cada capítulo lleva número, nombre y una frase guía,
// y un índice lateral con barra de progreso acompaña el desplazamiento.

/// (id de la sección, nombre en español, nombre en inglés)
const CAPITULOS: [(&str, &str, &str); 7] = [
    ("focus", "Qué hago", "What I do"),
    ("featured", "Lo que construí", "What I built"),
    ("qa", "Cómo lo pruebo", "How I test it"),
    ("experience", "Dónde lo apliqué", "Where I applied it"),
    ("skills", "Con qué trabajo", "What I work with"),
    ("education", "Mi base", "My background"),
    ("contact", "Hablemos", "Let's talk"),
];

/// Pone el rótulo del capítulo al comienzo de la sección y, si hay, la frase guía tras el título.
fn capitulo(l: Idioma, html: String, n: usize, entrada: Option<&str>) -> String {
    let (_, es, en) = CAPITULOS[n - 1];
    let rotulo = format!(r#"<p class="capitulo" data-anim><span class="cap-n">{n:02}</span><span>{}</span></p>"#, x(l, es, en));
    let mut o = html;
    if let Some(i) = o.find("<section") {
        if let Some(fin) = o[i..].find('>') {
            o.insert_str(i + fin + 1, &rotulo);
        }
    }
    if let Some(t) = entrada {
        if let Some(i) = o.find("</h2>") {
            o.insert_str(i + 5, &format!(r#"<p class="entrada" data-anim>{}</p>"#, e(t)));
        }
    }
    o
}

fn indice(l: Idioma) -> String {
    let mut o = format!(
        r#"<div class="progreso" aria-hidden="true"><span></span></div><nav class="indice" aria-label="{}"><ol>"#,
        x(l, "Recorrido de la página", "Page tour")
    );
    for (i, (id, es, en)) in CAPITULOS.iter().enumerate() {
        let _ = write!(o, r##"<li><a href="#{id}" data-cap="{id}"><span class="cap-n">{:02}</span><span class="cap-t">{}</span></a></li>"##, i + 1, x(l, es, en));
    }
    o.push_str("</ol></nav>");
    o
}

fn recorrido(l: Idioma) -> String {
    let enfoque = capitulo(
        l,
        enfoque(l),
        1,
        Some(x(
            l,
            "Me especializo en aplicaciones web completas. Estoy aprendiendo los 3 stacks y las 3 bases de datos que más piden las empresas. En cada stack, los proyectos hechos se pueden abrir y los demás están en construcción.",
            "I focus on full web applications. I am learning the 3 stacks and 3 databases employers ask for most. In each stack, finished projects can be opened and the rest are in progress.",
        )),
    );
    let destacado = capitulo(l, destacado(l), 2, None);
    let experiencia = capitulo(
        l,
        experiencia(l),
        4,
        Some(x(l, "Dónde puse en práctica lo que sé y dónde aprendí a escuchar a quien usa las cosas.", "Where I put what I know into practice and learned to listen to the people who use things.")),
    );
    let habilidades = capitulo(
        l,
        habilidades(l),
        5,
        Some(x(l, "Las herramientas que uso en esos proyectos, agrupadas por capa.", "The tools I use in those projects, grouped by layer.")),
    );
    let formacion = capitulo(
        l,
        formacion(l),
        6,
        Some(x(l, "Mis estudios, idiomas y cursos.", "My studies, languages and courses.")),
    );
    let contacto = capitulo(l, contacto(l), 7, None);
    // La sección de QA es texto fijo, con su rótulo de capítulo incluido.
    let qa = match l {
        Idioma::Es => include_str!("qa_es.html"),
        Idioma::En => include_str!("qa_en.html"),
    };
    let qa = qa.replace("<!--QA_POR_PROYECTO-->", &qa_por_proyecto(l));
    [
        format!(r#"<div class="trio">{enfoque}</div>"#),
        destacado,
        proyectos(l),
        qa.to_string(),
        format!(r#"<div class="trio">{experiencia}{habilidades}</div>"#),
        formacion,
        contacto,
    ]
    .join("\n")
}

fn experiencia(l: Idioma) -> String {
    let mut o = format!(
        r#"<section id="experience" class="seccion col"><h2 class="titulo" data-anim>{}{}</h2><ol class="linea-tiempo" data-linea>"#,
        icono("maletin", "ico-t"),
        x(l, "Experiencia profesional", "Professional experience")
    );
    for (i, emp) in EXPERIENCIA.iter().enumerate() {
        let varios = emp.puestos.len() > 1;
        let titulo = format!(
            r#"<span class="exp-cab"><span class="h3like">{}{}</span><time>{}</time></span>"#,
            icono("maletin", "ico-s"),
            e(emp.nombre.g(l)),
            e(emp.periodo.g(l))
        );
        let mut cuerpo = format!(r#"<p class="suave chico">{}</p><div class="puestos">"#, e(emp.lugar));
        for pu in emp.puestos {
            let clase = if varios { "puesto con-borde" } else { "puesto" };
            let fecha = if varios { format!(r#"<span class="suave chico">{}</span>"#, e(pu.fecha.g(l))) } else { String::new() };
            let _ = write!(cuerpo, r#"<div class="{clase}"><div class="exp-cab"><h4>{}</h4>{fecha}</div><ul class="puntos">"#, e(pu.titulo.g(l)));
            for pt in pu.puntos {
                let _ = write!(cuerpo, "<li><span class=\"vineta\"></span><span>{}</span></li>", e(pt.g(l)));
            }
            cuerpo.push_str("</ul>");
            if let Some(en) = &pu.enlace {
                let _ = write!(cuerpo, r#"<p class="chico"><a class="enlace" href="{}" target="_blank" rel="noopener noreferrer">{} →</a></p>"#, e(en.url), e(en.texto.g(l)));
            }
            cuerpo.push_str("</div>");
        }
        cuerpo.push_str("</div>");
        let _ = write!(
            o,
            r#"<li data-anim><span class="marca"></span><div class="exp">{}</div></li>"#,
            desplegable("h3", "exp-d", &titulo, &cuerpo, i == 0)
        );
    }
    o.push_str("</ol></section>");
    o
}

fn habilidades(l: Idioma) -> String {
    let grupo_html = |grupo: &T, items: &[T]| {
        let ic = match grupo.g(Idioma::Es) {
            "Frontend" => "sistema",
            "Backend" => "servidor",
            "Bases de datos" => "base",
            "APIs y arquitectura" => "capas",
            "Pruebas" => "verificar",
            "Despliegue y herramientas" => "nube",
            _ => "codigo",
        };
        let mut g = format!(r#"<div><dt>{}{}</dt><dd>"#, icono(ic, "ico-s"), e(grupo.g(l)));
        for i in items {
            let _ = write!(g, "<span>{}{}</span>", logo_de(i.g(Idioma::Es), "lg", true), e(i.g(l)));
        }
        g.push_str("</dd></div>");
        g
    };
    let mut o = format!(
        r#"<section id="skills" class="seccion col"><h2 class="titulo" data-anim>{}{}</h2><div data-anim><dl class="habil">"#,
        icono("codigo", "ico-t"),
        x(l, "Habilidades técnicas", "Technical skills")
    );
    for (grupo, items) in HABILIDADES.iter() {
        o.push_str(&grupo_html(grupo, items));
    }
    o.push_str("</dl>");
    o.push_str("</div></section>");
    o
}

fn formacion(l: Idioma) -> String {
    let mut o = format!(
        r#"<section id="education" class="contenedor seccion"><h2 class="titulo" data-anim>{}{}</h2><div class="form-top">"#,
        icono("birrete", "ico-t"),
        x(l, "Formación", "Education")
    );
    // Estudios: tarjeta destacada
    for (t, d, f, _) in EDUCACION.iter() {
        let _ = write!(
            o,
            r#"<article class="caja form-card" data-anim><span class="form-ico">{}</span><div><p class="form-et">{}</p><h3>{}</h3><p class="suave">{}</p><p class="form-fecha">{}</p></div></article>"#,
            icono("birrete", "ico"),
            x(l, "Estudios", "Degree"),
            e(d.g(l)),
            e(t.g(l)),
            e(f.g(l))
        );
    }
    // Idiomas: dos filas con su nivel
    let idioma = |n: &str, nivel: &str, det: &str| format!(r#"<li><div><b>{}</b><span class="suave chico">{}</span></div><span class="nivel-et">{}</span></li>"#, e(n), e(det), e(nivel));
    let _ = write!(
        o,
        r#"<article class="caja form-card" data-anim><span class="form-ico">{}</span><div class="crece"><p class="form-et">{}</p><ul class="idiomas">{}{}</ul></div></article></div>"#,
        icono("globo", "ico"),
        x(l, "Idiomas", "Languages"),
        idioma(x(l, "Español", "Spanish"), x(l, "Nativo", "Native"), x(l, "Lengua materna", "Mother tongue")),
        idioma(x(l, "Inglés", "English"), x(l, "Intermedio", "Intermediate"), "Centro Boliviano Americano (CBA) · 2019 — 2025"),
    );
    // Cursos: tarjetas pequeñas en rejilla
    let _ = write!(o, r#"<h3 class="grupo" data-anim><span>{}</span><span class="regla"></span></h3><ul class="rejilla-3 certs">"#, x(l, "Cursos y certificaciones", "Courses and certifications"));
    for (t, d, f, en) in CERTIFICACIONES.iter() {
        let cert = match en {
            Some(u) => format!(r#"<a class="enlace chico" href="{}" target="_blank" rel="noopener noreferrer">{} →</a>"#, e(u), x(l, "Ver certificado", "View certificate")),
            None => String::new(),
        };
        let _ = write!(
            o,
            r#"<li class="caja cert" data-anim>{}<b>{}</b><p class="suave chico">{}</p><p class="form-fecha">{}</p>{cert}</li>"#,
            icono("medalla", "ico-s"),
            e(t.g(l)),
            e(d.g(l)),
            e(f.g(l))
        );
    }
    o.push_str("</ul></section>");
    o
}

fn contacto(l: Idioma) -> String {
    let mut o = format!(
        r#"<section id="contact" class="contenedor seccion"><div class="contacto" data-anim><p class="sobre">{}</p><h2>{}</h2><p class="suave">{}</p><div class="acciones centro">"#,
        x(l, "Contacto", "Contact"),
        x(l, "¿Tienes un proyecto o una vacante?", "Have a project or an opening?"),
        x(
            l,
            "Escríbeme y te respondo. Disponibilidad inmediata, en modalidad remota o presencial en La Paz / El Alto.",
            "Write to me and I'll get back to you. Available right away, remotely or on site in La Paz / El Alto."
        )
    );
    let _ = write!(o, r#"<a class="boton principal redondo" href="mailto:{CORREO}">{}{CORREO}</a>"#, icono("correo", "ico"));
    o.push_str(&pastilla(WHATSAPP, "WhatsApp", None));
    o.push_str(&pastilla(LINKEDIN, "LinkedIn", Some("linkedin")));
    o.push_str(&pastilla("/CV_PedroChacollaSistemas.pdf", x(l, "Descargar CV", "Download CV"), None));
    o.push_str("</div></div></section>");
    o
}

pub fn inicio(l: Idioma) -> String {
    let m = Meta {
        titulo: x(l, "Pedro Chacolla — Full stack junior y QA | La Paz, Bolivia", "Pedro Chacolla — Junior full stack & QA | La Paz, Bolivia").to_string(),
        descripcion: x(
            l,
            "Pedro Abad Chacolla, full stack junior y QA en La Paz, Bolivia. Desarrollo soluciones tecnológicas y cuido su calidad.",
            "Pedro Abad Chacolla, junior full stack and QA based in La Paz, Bolivia. I build technology solutions and look after their quality.",
        )
        .to_string(),
        ruta_es: Idioma::Es.inicio().to_string(),
        ruta_en: Idioma::En.inicio().to_string(),
        imagen: PROYECTOS[PRINCIPAL].imagen.unwrap_or("/me.jpg"),
    };
    let cuerpo = [indice(l), hero(l), recorrido(l)].join("\n");
    documento(l, &m, l.otro().inicio(), &cuerpo)
}

// ---------- Página de un proyecto ----------

/// Cuántos errores, casos y pruebas automáticas tiene un proyecto.
fn resumen_qa(l: Idioma, q: &qa::Qa) -> String {
    match l {
        Idioma::Es => format!("{} errores reportados · {} casos de prueba · {} pruebas automáticas", q.fallos.len(), q.casos.len(), q.automaticas),
        Idioma::En => format!("{} bugs reported · {} test cases · {} automated tests", q.fallos.len(), q.casos.len(), q.automaticas),
    }
}

/// Tarjetas del inicio con el control de calidad de cada proyecto.
fn qa_por_proyecto(l: Idioma) -> String {
    let mut o = String::from(r#"<ul class="rejilla-3 certs">"#);
    for q in qa::QA {
        let Some(p) = PROYECTOS.iter().find(|p| p.slug == q.slug) else { continue };
        let nombre = p.titulo.g(l).split(':').next().unwrap_or_default();
        let _ = write!(
            o,
            r##"<li class="caja cert" data-anim><b>{}</b><p class="suave chico">{}</p><a class="enlace chico" href="{}#qa">{} →</a></li>"##,
            e(nombre),
            e(&resumen_qa(l, q)),
            l.proyecto(p.slug),
            x(l, "Ver el detalle", "See the detail")
        );
    }
    o.push_str("</ul>");
    o
}

/// Control de calidad en la página de un proyecto: plan, casos y errores.
fn seccion_qa(l: Idioma, q: &qa::Qa) -> String {
    let mut o = String::from(r#"<section id="qa" class="qa-proy">"#);
    let _ = write!(
        o,
        r#"<h3 class="grupo" data-anim><span>{}</span><span class="regla"></span></h3><p class="qa-resumen" data-anim>{}</p><p class="suave chico" data-anim>{} {}. {}</p>"#,
        x(l, "Control de calidad", "Quality assurance"),
        e(&resumen_qa(l, q)),
        x(l, "Ejecutado el", "Run on"),
        e(qa::FECHA.g(l)),
        x(
            l,
            "Cada caso dice si pasa o falla; los errores se pudieron reproducir y siguen abiertos.",
            "Each case shows whether it passes or fails; every bug was reproduced and is still open."
        )
    );

    // Plan, con el resultado calculado a partir de los errores abiertos
    let mut plan = String::new();
    for (k, v) in q.plan {
        let _ = write!(plan, "<p><b>{}:</b> {}</p>", e(k.g(l)), e(v.g(l)));
    }
    let cuantos = |g: qa::Grave| q.fallos.iter().filter(|f| f.grave == g).count();
    let (criticos, altos) = (cuantos(qa::Grave::Critico), cuantos(qa::Grave::Alto));
    let resultado = match (l, criticos + altos) {
        (Idioma::Es, 0) => "cumple el criterio de salida.".to_string(),
        (Idioma::En, 0) => "meets the exit criteria.".to_string(),
        (Idioma::Es, _) => format!("no cumple el criterio de salida; errores abiertos: {criticos} críticos y {altos} altos."),
        (Idioma::En, _) => format!("does not meet the exit criteria; open bugs: {criticos} critical and {altos} high."),
    };
    let _ = write!(plan, "<p><b>{}:</b> {}</p>", x(l, "Resultado", "Result"), resultado);
    let titulo = format!("<span>{}</span>", x(l, "Plan de pruebas", "Test plan"));
    o.push_str(&desplegable("h4", "qa-caja", &titulo, &plan, false));

    let fallan = q.casos.iter().filter(|c| matches!(c.estado, qa::Estado::Falla(_))).count();
    let mut casos = String::from(r#"<ol class="qa-casos">"#);
    for c in q.casos {
        let (clase, estado) = match c.estado {
            qa::Estado::Auto => ("", x(l, "Pasa · automática", "Pass · automated").to_string()),
            qa::Estado::Manual => ("", x(l, "Pasa · manual", "Pass · manual").to_string()),
            qa::Estado::Falla(id) => (" falla", format!("{} · {id}", x(l, "Falla", "Fail"))),
        };
        let _ = write!(
            casos,
            r#"<li><b>{}:</b> {} <span class="qa-estado{clase}">{estado}</span></li>"#,
            e(c.accion.g(l)),
            e(c.esperado.g(l))
        );
    }
    casos.push_str("</ol>");
    let pasan = q.casos.len() - fallan;
    let titulo = match l {
        Idioma::Es => format!("<span>{} casos de prueba: {pasan} pasan y {fallan} fallan</span>", q.casos.len()),
        Idioma::En => format!("<span>{} test cases: {pasan} pass and {fallan} fail</span>", q.casos.len()),
    };
    o.push_str(&desplegable("h4", "qa-caja", &titulo, &casos, false));

    let _ = write!(o, r#"<h4 class="qa-sub" data-anim>{}</h4>"#, x(l, "Errores reportados", "Reported bugs"));
    for f in q.fallos {
        let mut cuerpo = String::from("<ol>");
        for paso in f.pasos {
            let _ = write!(cuerpo, "<li>{}</li>", e(paso.g(l)));
        }
        let _ = write!(
            cuerpo,
            "</ol><p><b>{}:</b> {}</p><p><b>{}:</b> {}</p><p><b>{}:</b> {}</p>",
            x(l, "Esperado", "Expected"),
            e(f.esperado.g(l)),
            x(l, "Obtenido", "Actual"),
            e(f.obtenido.g(l)),
            x(l, "Sugerencia", "Suggestion"),
            e(f.sugerencia.g(l))
        );
        let titulo = format!(
            r#"<span><span class="qa-grave">{} · {}</span>{}</span>"#,
            f.id,
            f.grave.nombre().g(l),
            e(f.titulo.g(l))
        );
        o.push_str(&desplegable("h5", "qa-caja", &titulo, &cuerpo, false));
    }
    let _ = write!(
        o,
        r#"<p class="nota" data-anim><a href="/qa/{}" download>{} →</a></p>"#,
        q.csv,
        x(l, "Descargar los reportes para importarlos en Jira (CSV, en inglés)", "Download the reports to import into Jira (CSV)")
    );

    let _ = write!(
        o,
        r#"<h4 class="qa-sub" data-anim>{}</h4><p class="suave chico" data-anim><b>{}.</b> {}</p>"#,
        x(l, "Pruebas automáticas", "Automated tests"),
        match l {
            Idioma::Es => format!("{} pruebas", q.automaticas),
            Idioma::En => format!("{} tests", q.automaticas),
        },
        e(q.sobre.g(l))
    );
    if let Some(url) = q.codigo {
        let _ = write!(o, r#"<p class="nota" data-anim><a href="{url}" target="_blank" rel="noopener noreferrer">{} →</a></p>"#, x(l, "Qué cubren y cómo correrlas", "What they cover and how to run them"));
    }
    if let Some((texto, url)) = q.extra {
        let _ = write!(o, r#"<p class="nota" data-anim><a href="{url}" download>{} →</a></p>"#, e(texto.g(l)));
    }
    o.push_str("</section>");
    o
}

pub fn proyecto(l: Idioma, i: usize) -> String {
    let p = &PROYECTOS[i];
    let titulo = p.titulo.g(l);
    let m = Meta {
        titulo: format!("{titulo} — Pedro Chacolla"),
        descripcion: p.descripcion.g(l).to_string(),
        ruta_es: Idioma::Es.proyecto(p.slug),
        ruta_en: Idioma::En.proyecto(p.slug),
        imagen: p.imagen.unwrap_or("/me.jpg"),
    };

    let mut o = String::from(r#"<article class="contenedor pagina-proy">"#);
    let _ = write!(
        o,
        r#"<a class="migas" href="{}#projects">← {}</a><p class="sobre" data-anim>{}"#,
        l.inicio(),
        x(l, "Todos los proyectos", "All projects"),
        e(p.periodo.g(l))
    );
    if let Some(n) = p.stack {
        let _ = write!(o, r#" · <a class="chip-stack" href="{}#focus">Stack {}</a>"#, l.inicio(), e(&nombre_stack(l, n)));
    }
    let _ = write!(
        o,
        r#"</p><h1 class="h1-proy" data-anim><span class="color" style="background:{}" aria-hidden="true"></span>{}</h1><p class="lead" data-anim>{}</p>"#,
        p.color,
        e(titulo),
        e(p.descripcion.g(l))
    );
    let mut botones = boton(p.demo, x(l, "Abrir la demo", "Open the demo"), "enlace", true);
    if let Some(r) = p.repo {
        botones.push_str(&boton(&format!("{GH}{r}"), x(l, "Ver el código", "View the code"), "github", false));
    }
    let _ = write!(o, r#"<div class="acciones" data-anim>{botones}</div>"#);

    // Capturas
    match (p.imagen, p.imagen_movil) {
        (Some(img), Some(mov)) => {
            let _ = write!(
                o,
                r#"<div class="capturas grande" data-anim><figure class="captura"><img src="{img}" alt="{}" width="2000" height="1280"></figure><figure class="captura movil"><img src="{mov}" alt="{}" width="780" height="1520"></figure></div>"#,
                e(&format!("{titulo}: {}", x(l, "panel de la paquetería", "staff panel"))),
                e(&format!("{titulo}: {}", x(l, "vista del cliente", "customer view")))
            );
        }
        (Some(img), None) => {
            let _ = write!(
                o,
                r#"<a class="captura grande-solo" data-anim href="{}" target="_blank" rel="noopener noreferrer" aria-label="{}"><img src="{img}" alt="{}" width="1280" height="800"></a>"#,
                e(p.demo),
                e(&format!("{} — {}", x(l, "Abrir la demo de", "Open the demo of"), titulo)),
                e(&format!("{titulo}: {}", x(l, "panel principal", "main dashboard")))
            );
        }
        _ => {
            let _ = write!(
                o,
                r#"<div class="sin-captura" data-anim><span class="estado construccion">{}</span><span class="suave chico">{}</span></div>"#,
                x(l, "En mantenimiento", "Under maintenance"),
                x(l, "La captura del panel estará disponible pronto.", "The dashboard screenshot will be available soon.")
            );
        }
    }

    // Contexto, tecnología y enfoque
    let _ = write!(
        o,
        r#"<div class="bloques dos-col" data-anim><div><h3>{}</h3><p>{}</p></div><div><h3>{}</h3>{}</div></div>"#,
        x(l, "Contexto", "Context"),
        e(p.contexto.g(l)),
        x(l, "Tecnología", "Technology"),
        etiquetas(p.etiquetas)
    );

    if !p.bloques.is_empty() {
        o.push_str(r#"<div class="bloques" data-anim>"#);
        for (t, tx) in p.bloques {
            let _ = write!(o, "<div><h3>{}</h3><p>{}</p></div>", e(t.g(l)), e(tx.g(l)));
        }
        o.push_str("</div>");
    }
    if let Some(n) = p.nota {
        let _ = write!(o, r#"<p class="nota" data-anim>{}</p>"#, e(n.g(l)));
    }

    if let Some(q) = qa::de(p.slug) {
        o.push_str(&seccion_qa(l, q));
    }

    // Relacionados: mismo stack
    if let Some(n) = p.stack {
        let rel: Vec<&Proyecto> = PROYECTOS.iter().filter(|q| q.stack == Some(n) && q.slug != p.slug).collect();
        if !rel.is_empty() {
            let _ = write!(
                o,
                r#"<h3 class="grupo" data-anim><span>{}</span><span class="regla"></span></h3><ul class="relacionados" data-anim>"#,
                x(l, "Más proyectos del mismo stack", "More projects on the same stack")
            );
            for q in rel {
                let _ = write!(o, r#"<li><a href="{}"><b>{}</b><span class="suave chico">{}</span></a></li>"#, l.proyecto(q.slug), e(q.titulo.g(l)), e(q.descripcion.g(l)));
            }
            o.push_str("</ul>");
        }
    }

    // Anterior y siguiente
    let ant = if i == 0 { PROYECTOS.len() - 1 } else { i - 1 };
    let sig = (i + 1) % PROYECTOS.len();
    let _ = write!(
        o,
        r#"<nav class="vecinos" aria-label="{}"><a href="{}"><span class="suave chico">← {}</span><b>{}</b></a><a class="der" href="{}"><span class="suave chico">{} →</span><b>{}</b></a></nav></article>"#,
        x(l, "Otros proyectos", "Other projects"),
        l.proyecto(PROYECTOS[ant].slug),
        x(l, "Anterior", "Previous"),
        e(PROYECTOS[ant].titulo.g(l)),
        l.proyecto(PROYECTOS[sig].slug),
        x(l, "Siguiente", "Next"),
        e(PROYECTOS[sig].titulo.g(l)),
    );

    documento(l, &m, &l.otro().proyecto(p.slug), &o)
}

/// Rutas de todas las páginas, para el mapa del sitio.
pub fn rutas() -> Vec<String> {
    let mut v = Vec::new();
    for l in Idioma::TODOS {
        v.push(l.inicio().to_string());
        for p in PROYECTOS {
            v.push(l.proyecto(p.slug));
        }
    }
    v
}
