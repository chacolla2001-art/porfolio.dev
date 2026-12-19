//! Construcción del HTML. Sin plantillas ni dependencias: texto con `format!`.
//! Cada página se genera en los dos idiomas (`Idioma`).

use crate::datos::*;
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
        "sistema" => r#"<path d="M3 5a1 1 0 0 1 1 -1h16a1 1 0 0 1 1 1v10a1 1 0 0 1 -1 1h-16a1 1 0 0 1 -1 -1v-10z"/><path d="M7 20h10"/><path d="M9 16v4"/><path d="M15 16v4"/>"#,
        _ => "",
    };
    format!(
        r#"<svg class="{clase}" width="24" height="24" viewBox="0 0 24 24" stroke-width="2" stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{cuerpo}</svg>"#
    )
}

fn etiquetas(lista: &[&str]) -> String {
    let mut o = String::from(r#"<ul class="etiquetas">"#);
    for t in lista {
        let _ = write!(o, "<li>{}</li>", e(t));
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

fn estado(l: Idioma, est: Estado) -> String {
    let clase = if est == Estado::EnUso { "estado en-uso" } else { "estado construccion" };
    format!(r#"<span class="{clase}">{}</span>"#, est.etiqueta(l))
}

fn nombre_stack(l: Idioma, n: usize) -> String {
    let s = &STACKS[n - 1];
    format!("{} · {}", s.numero, s.nombre.g(l))
}

// ---------- Piezas comunes ----------

/// Panel lateral: identidad, contacto y menú siempre a la vista (en móvil queda arriba).
fn lateral(l: Idioma, ruta_otra: &str, h1: bool) -> String {
    let base = l.inicio();
    let nombre = if h1 { "h1" } else { "p" };
    let items = [
        (x(l, "Proyectos", "Projects"), "projects"),
        (x(l, "Enfoque", "Focus"), "focus"),
        (x(l, "Experiencia", "Experience"), "experience"),
        (x(l, "Habilidades", "Skills"), "skills"),
        (x(l, "Formación", "Education"), "education"),
    ];
    let mut menu = String::new();
    for (t, h) in items {
        let _ = write!(menu, r##"<a href="{base}#{h}" data-sec="{h}">{t}</a>"##);
    }
    let otro = l.otro();
    format!(
        r#"<aside class="lateral"><div class="lat-sup"><a class="marca-lat" href="{base}"><img src="/me.png" alt="" width="56" height="56"><span><{nombre} class="nombre">Pedro Abad Chacolla</{nombre}><span class="rol">{rol}</span></span></a><div class="herr"><a class="idioma" href="{ruta_otra}" hreflang="{oc}" lang="{oc}" aria-label="{aria_idioma}">{os}</a><button id="tema" type="button" aria-label="{aria_tema}"><span class="t-claro">{sol}</span><span class="t-oscuro">{luna}</span><span class="t-auto">{sis}</span></button></div></div>
<p class="insignia"><span class="punto"></span>{disp}</p>
<p class="bio">{bio}</p>
<div class="acciones"><a class="boton principal" href="/cv.pdf" target="_blank" rel="noopener">{cv}</a><a class="boton" href="mailto:{CORREO}">{correo}{mail}</a></div>
<ul class="redes"><li><a href="{LINKEDIN}" target="_blank" rel="noopener noreferrer">LinkedIn</a></li><li><a href="{GITHUB}" target="_blank" rel="noopener noreferrer">GitHub</a></li><li><a href="{WHATSAPP}" target="_blank" rel="noopener noreferrer">WhatsApp</a></li></ul>
<nav class="menu" aria-label="{secc}">{menu}</nav></aside>"#,
        rol = x(l, "Programador", "Programmer"),
        oc = otro.codigo(),
        os = otro.siglas(),
        aria_idioma = x(l, "Read this page in English", "Leer esta página en español"),
        aria_tema = x(l, "Cambiar tema", "Change theme"),
        sol = icono("sol", "ico"),
        luna = icono("luna", "ico"),
        sis = icono("sistema", "ico"),
        disp = x(l, "Disponible para trabajar", "Available for work"),
        bio = x(
            l,
            "Programador de La Paz, Bolivia. Construyo aplicaciones web de punta a punta y las publico en línea. Remoto o presencial en La Paz y El Alto.",
            "Programmer from La Paz, Bolivia. I build web applications end to end and publish them online. Remote, or on site in La Paz and El Alto.",
        ),
        cv = x(l, "Descargar CV", "Download CV"),
        correo = icono("correo", "ico"),
        mail = x(l, "Escríbeme", "Email me"),
        secc = x(l, "Secciones", "Sections"),
    )
}

fn pie(l: Idioma) -> String {
    format!(
        r#"<footer class="pie-pagina"><span>&copy; 2026 Pedro Abad Chacolla Espinoza</span><a href="mailto:{CORREO}">{CORREO}</a><span>{}</span></footer>"#,
        x(l, "Hecho con Rust", "Built with Rust")
    )
}

struct Meta<'a> {
    titulo: String,
    descripcion: String,
    ruta_es: String,
    ruta_en: String,
    imagen: &'a str,
}

fn documento(l: Idioma, m: &Meta, ruta_otra: &str, h1: bool, cuerpo: &str) -> String {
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
<link rel="alternate" hreflang="x-default" href="{sitio}{ruta_en}">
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
}})();
</script>
</head>
<body>
<div class="envoltura">
{lat}
<main>
{cuerpo}
{pie}
</main>
</div>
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
        lat = lateral(l, ruta_otra, h1),
        pie = pie(l),
    )
}

// ---------- Inicio ----------

fn etiquetas_n(lista: &[&str], n: usize) -> String {
    etiquetas(&lista[..lista.len().min(n)])
}

fn miniatura(l: Idioma, p: &Proyecto) -> String {
    match p.imagen {
        Some(i) => format!(r#"<img alt="" src="{}" width="640" height="400" loading="lazy">"#, e(i)),
        None => format!(r#"<span class="sin-img">{}</span>"#, x(l, "En mantenimiento", "Under maintenance")),
    }
}

fn tarjeta(l: Idioma, p: &Proyecto, grande: bool) -> String {
    let ruta = l.proyecto(p.slug);
    let mut enlaces = format!(r#"<a href="{}" target="_blank" rel="noopener noreferrer">Demo ↗</a>"#, e(p.demo));
    if let Some(r) = p.repo {
        let _ = write!(enlaces, r#"<a href="{GH}{r}" target="_blank" rel="noopener noreferrer">{} ↗</a>"#, x(l, "Código", "Code"));
    }
    let clase = if grande { "proy grande" } else { "proy" };
    let reciente = if grande { format!(r#"<span class="estado en-uso">{}</span>"#, x(l, "Más reciente", "Latest")) } else { String::new() };
    format!(
        r#"<article class="{clase}" data-anim><a class="miniatura" href="{ruta}" aria-label="{}">{}</a><div class="cuerpo"><h3><span class="color" style="background:{}" aria-hidden="true"></span><a href="{ruta}">{}</a>{reciente}</h3><p class="desc">{}</p>{}<p class="enlaces-mini"><a href="{ruta}">{} →</a>{enlaces}</p></div></article>"#,
        e(p.titulo.g(l)),
        miniatura(l, p),
        p.color,
        e(p.titulo.g(l)),
        e(p.descripcion.g(l)),
        etiquetas_n(p.etiquetas, if grande { 5 } else { 3 }),
        x(l, "Detalles", "Details"),
    )
}

fn proyectos(l: Idioma) -> String {
    let mut o = format!(r#"<section id="projects" class="seccion"><h2 class="titulo">{}</h2><div class="rejilla-proy">"#, x(l, "Proyectos", "Projects"));
    o.push_str(&tarjeta(l, &PROYECTOS[PRINCIPAL], true));
    for (i, p) in PROYECTOS.iter().enumerate() {
        if i != PRINCIPAL && p.destacado {
            o.push_str(&tarjeta(l, p, false));
        }
    }
    for (i, p) in PROYECTOS.iter().enumerate() {
        if i != PRINCIPAL && !p.destacado {
            o.push_str(&tarjeta(l, p, false));
        }
    }
    o.push_str("</div></section>");
    o
}

fn enfoque(l: Idioma) -> String {
    let mut o = format!(
        r#"<section id="focus" class="seccion"><h2 class="titulo">{}</h2><p class="sub">{}</p><ul class="filas">"#,
        x(l, "Enfoque", "Focus"),
        x(l, "Tres stacks y tres bases de datos, elegidos por demanda laboral.", "Three stacks and three databases, chosen for job demand.")
    );
    for s in STACKS {
        let mut ayuda = s.motivo.g(l).to_string();
        if let Some(sig) = s.siguiente {
            ayuda = format!("{ayuda} {} {}", x(l, "Siguiente paso:", "Next step:"), sig.g(l));
        }
        let mut enl = String::new();
        for p in s.proyectos {
            let (href, ext) = if externo(p.url) { (p.url.to_string(), r#" target="_blank" rel="noopener noreferrer""#) } else { (l.proyecto(p.url), "") };
            let _ = write!(enl, r#"<a href="{}"{ext}>{}</a>"#, e(&href), e(p.texto.g(l)));
        }
        let _ = write!(
            o,
            r#"<li class="fila-stack" title="{}"><span class="num">{}</span><div><b>{}</b><span class="suave chico">{}</span><span class="enlaces-mini">{enl}</span></div>{}</li>"#,
            e(&ayuda),
            s.numero,
            e(s.nombre.g(l)),
            e(s.capas[1].1.g(l)),
            estado(l, s.estado)
        );
    }
    o.push_str(r#"</ul><ul class="bases">"#);
    for b in BASES {
        let mut ayuda = format!("{} {}", b.motivo.g(l), b.evidencia.g(l));
        if let Some(sig) = b.siguiente {
            ayuda = format!("{ayuda} {} {}", x(l, "Siguiente paso:", "Next step:"), sig.g(l));
        }
        let _ = write!(o, r#"<li title="{}"><b>{}</b>{}</li>"#, e(&ayuda), e(b.nombre), estado(l, b.estado));
    }
    let _ = write!(o, r#"<li class="suave chico">{}</li></ul></section>"#, e(OTRAS_BASES.g(l)));
    o
}

fn experiencia(l: Idioma) -> String {
    let mut o = format!(r#"<section id="experience" class="seccion"><h2 class="titulo">{}</h2><ul class="filas exp">"#, x(l, "Experiencia", "Experience"));
    for emp in EXPERIENCIA {
        let _ = write!(o, r#"<li><div class="exp-cab"><b title="{}">{}</b><time>{}</time></div><ul>"#, e(emp.lugar), e(emp.nombre), e(emp.periodo.g(l)));
        for pu in emp.puestos {
            let enlace = match &pu.enlace {
                Some(en) => format!(r#" · <a class="enlace" href="{}" target="_blank" rel="noopener noreferrer">{}</a>"#, e(en.url), e(en.texto.g(l))),
                None => String::new(),
            };
            let detalle: Vec<&str> = pu.puntos.iter().map(|t| t.g(l)).collect();
            let fecha = if emp.puestos.len() > 1 { format!(" ({})", pu.fecha.g(l)) } else { String::new() };
            let _ = write!(o, r#"<li class="suave" title="{}">{}{}{enlace}</li>"#, e(&detalle.join(" ")), e(pu.titulo.g(l)), e(&fecha));
        }
        o.push_str("</ul></li>");
    }
    let atencion: Vec<String> = ATENCION.iter().map(|(n, f)| format!("{} ({})", n, f.g(l))).collect();
    let _ = write!(
        o,
        r#"<li><div class="exp-cab"><b>{}</b></div><ul><li class="suave">{}</li></ul></li></ul></section>"#,
        x(l, "Atención al cliente", "Customer service"),
        e(&atencion.join(" · "))
    );
    o
}

fn habilidades(l: Idioma) -> String {
    let mut o = format!(r#"<section id="skills" class="seccion"><h2 class="titulo">{}</h2><dl class="habil">"#, x(l, "Habilidades", "Skills"));
    for (grupo, items) in HABILIDADES {
        let lista: Vec<&str> = items.iter().map(|i| i.g(l)).collect();
        let _ = write!(o, "<div><dt>{}</dt><dd>{}</dd></div>", e(grupo.g(l)), e(&lista.join(" · ")));
    }
    o.push_str("</dl></section>");
    o
}

fn formacion(l: Idioma) -> String {
    let mut o = format!(r#"<section id="education" class="seccion"><h2 class="titulo">{}</h2><ul class="filas exp">"#, x(l, "Formación", "Education"));
    for (t, d, f) in EDUCACION.iter().chain(CERTIFICACIONES.iter()) {
        let _ = write!(o, r#"<li><div class="exp-cab"><b>{}</b><time>{}</time></div><p class="suave">{}</p></li>"#, e(t.g(l)), e(f.g(l)), e(d.g(l)));
    }
    let _ = write!(
        o,
        r#"<li><div class="exp-cab"><b>{}</b></div><p class="suave">{}</p></li></ul></section>"#,
        x(l, "Idiomas", "Languages"),
        x(l, "Español nativo · Inglés intermedio", "Spanish native · English intermediate")
    );
    o
}

pub fn inicio(l: Idioma) -> String {
    let m = Meta {
        titulo: x(l, "Pedro Chacolla — Programador | La Paz, Bolivia", "Pedro Chacolla — Programmer | La Paz, Bolivia").to_string(),
        descripcion: x(
            l,
            "Pedro Abad Chacolla, programador de La Paz, Bolivia. Aplicaciones web de punta a punta con TypeScript/Next.js, Java/Spring Boot y Python/FastAPI.",
            "Pedro Abad Chacolla, programmer from La Paz, Bolivia. Web applications end to end with TypeScript/Next.js, Java/Spring Boot and Python/FastAPI.",
        )
        .to_string(),
        ruta_es: Idioma::Es.inicio().to_string(),
        ruta_en: Idioma::En.inicio().to_string(),
        imagen: PROYECTOS[PRINCIPAL].imagen.unwrap_or("/me.png"),
    };
    let cuerpo = [proyectos(l), enfoque(l), experiencia(l), habilidades(l), formacion(l)].join("\n");
    documento(l, &m, l.otro().inicio(), true, &cuerpo)
}

// ---------- Página de un proyecto ----------

pub fn proyecto(l: Idioma, i: usize) -> String {
    let p = &PROYECTOS[i];
    let titulo = p.titulo.g(l);
    let m = Meta {
        titulo: format!("{titulo} — Pedro Chacolla"),
        descripcion: p.descripcion.g(l).to_string(),
        ruta_es: Idioma::Es.proyecto(p.slug),
        ruta_en: Idioma::En.proyecto(p.slug),
        imagen: p.imagen.unwrap_or("/me.png"),
    };

    let mut o = String::from(r#"<article class="pagina-proy">"#);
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

    documento(l, &m, &l.otro().proyecto(p.slug), false, &o)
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
