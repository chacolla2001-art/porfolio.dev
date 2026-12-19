//! Construcción del HTML de la página. Sin plantillas ni dependencias: texto con `format!`.

use crate::datos::*;
use std::fmt::Write;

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

fn boton(href: &str, texto: &str, icon: &str, principal: bool) -> String {
    let clase = if principal { "boton principal" } else { "boton" };
    format!(
        r#"<a class="{clase}" href="{}" target="_blank" rel="noopener noreferrer">{}{}</a>"#,
        e(href),
        icono(icon, "ico"),
        e(texto)
    )
}

fn pastilla(href: &str, texto: &str, icon: Option<&str>) -> String {
    let ico = icon.map(|i| icono(i, "ico")).unwrap_or_default();
    format!(
        r#"<a class="pastilla" href="{}" target="_blank" rel="noopener noreferrer">{ico}{}</a>"#,
        e(href),
        e(texto)
    )
}

fn estado(est: Estado) -> String {
    let clase = if est == Estado::EnUso { "estado en-uso" } else { "estado construccion" };
    format!(r#"<span class="{clase}">{}</span>"#, est.etiqueta())
}

fn cabecera() -> String {
    let items = [
        ("Enfoque", "#enfoque", "enfoque"),
        ("Proyectos", "#punto-de-recojo", "punto-de-recojo proyectos"),
        ("Experiencia", "#experiencia", "experiencia atencion"),
        ("Habilidades", "#habilidades", "habilidades"),
        ("Formación", "#formacion", "formacion"),
        ("Contacto", "#contacto", "contacto"),
    ];
    let mut o = String::from(r#"<header class="cab"><nav aria-label="Secciones">"#);
    for (t, h, s) in items {
        let _ = write!(o, r##"<a href="{h}" data-sec="{s}">{t}</a>"##);
    }
    let _ = write!(
        o,
        r#"<button id="tema" type="button" aria-label="Cambiar tema"><span class="t-claro">{}</span><span class="t-oscuro">{}</span><span class="t-auto">{}</span></button></nav></header>"#,
        icono("sol", "ico"),
        icono("luna", "ico"),
        icono("sistema", "ico")
    );
    o
}

fn hero() -> String {
    let mut o = String::from(r#"<section class="contenedor hero"><div class="hero-grid"><div data-anim>"#);
    o.push_str(
        r#"<div class="perfil"><img src="/me.png" alt="Pedro Chacolla" width="64" height="64"><span class="insignia"><span class="punto"></span>Available for work</span></div>
<p class="sobre">Programmer</p>
<h1>Pedro Abad Chacolla</h1>
<p class="lead" lang="en">I'm a programmer from La Paz, Bolivia, and a Systems Engineering graduate. I build web applications end to end, from the database and the API to the interface, and I publish them online with automated deployments.</p>
<p class="texto" lang="en">I'm available right away for remote work, or on site in La Paz and El Alto. My English is intermediate, and I'm happy to work with teams in any time zone.</p>
<nav class="acciones" aria-label="Contact and links" lang="en">"#,
    );
    o.push_str(r#"<a class="boton principal redondo" href="/cv.pdf" target="_blank" rel="noopener">Download CV</a>"#);
    o.push_str(&pastilla(&format!("mailto:{CORREO}"), "Email me", Some("correo")));
    o.push_str(&pastilla(LINKEDIN, "LinkedIn", Some("linkedin")));
    o.push_str(&pastilla(GITHUB, "GitHub", Some("github")));
    o.push_str("</nav>");
    o.push_str(
        r#"<dl class="datos" lang="en"><div><dt>13</dt><dd>applications online</dd></div><div><dt>2022</dt><dd>working continuously since</dd></div><div><dt>ES · EN</dt><dd>native · intermediate</dd></div></dl></div>"#,
    );
    o.push_str(
        r##"<a href="#punto-de-recojo" class="tarjeta-hero" data-anim aria-label="Ver el proyecto destacado: Punto de recojo"><p class="sobre-chico">Proyecto más reciente</p><div class="marco"><div class="recorte"><img src="/projects/punto-de-recojo-cliente.png" alt="Vista del cliente en Punto de recojo: código para recoger un paquete" width="390" height="760"></div><div class="pie"><p class="nombre">Punto de recojo</p><p class="suave">Control de paquetes para La Paz y El Alto</p><p class="ver">Ver el caso →</p></div></div></a>"##,
    );
    o.push_str("</div></section>");
    o
}

fn enfoque() -> String {
    let mut o = String::from(r#"<section id="enfoque" class="contenedor seccion">"#);
    let _ = write!(
        o,
        r#"<p class="sobre" data-anim>Enfoque profesional</p><h2 class="titulo" data-anim>{}Tres stacks full stack y tres bases de datos</h2>"#,
        icono("capas", "ico-t")
    );
    o.push_str(
        r#"<p class="sub" data-anim>Concentro mi trabajo en tres stacks y tres gestores de bases de datos, elegidos por la demanda que tienen en las ofertas de empleo. Lo que ya está publicado figura como «En uso»; lo que estoy construyendo, como «En construcción».</p>"#,
    );
    o.push_str(r#"<h3 class="grupo" data-anim><span>Full stacks</span><span class="regla"></span></h3><div class="rejilla-3">"#);
    for s in STACKS {
        let _ = write!(
            o,
            r#"<article class="stack" data-anim><div class="stack-cab"><span class="num">{}</span>{}</div><h4>{}</h4><dl class="capas">"#,
            s.numero,
            estado(s.estado),
            e(s.nombre)
        );
        for (capa, tec) in s.capas {
            let _ = write!(o, "<div><dt>{}</dt><dd>{}</dd></div>", e(capa), e(tec));
        }
        let _ = write!(o, r#"</dl><p class="motivo">{}</p><ul class="enlaces">"#, e(s.motivo));
        for p in s.proyectos {
            let _ = write!(
                o,
                r#"<li><a href="{}" target="_blank" rel="noopener noreferrer">{} →</a></li>"#,
                e(p.url),
                e(p.texto)
            );
        }
        o.push_str("</ul>");
        if let Some(sig) = s.siguiente {
            let _ = write!(o, r#"<p class="siguiente"><b>Siguiente paso:</b> {}</p>"#, e(sig));
        }
        o.push_str("</article>");
    }
    o.push_str(r#"</div><h3 class="grupo" data-anim><span>Gestores de bases de datos</span><span class="regla"></span></h3><div class="rejilla-3">"#);
    for b in BASES {
        let _ = write!(
            o,
            r#"<article class="stack" data-anim><div class="stack-cab"><h4 class="sin-margen">{}</h4>{}</div><p class="motivo">{}</p><p class="evidencia">{}</p>"#,
            e(b.nombre),
            estado(b.estado),
            e(b.motivo),
            e(b.evidencia)
        );
        if let Some(sig) = b.siguiente {
            let _ = write!(o, r#"<p class="siguiente"><b>Siguiente paso:</b> {}</p>"#, e(sig));
        }
        o.push_str("</article>");
    }
    let _ = write!(
        o,
        r#"</div><p class="nota" data-anim>{} Datos de demanda: <a href="https://survey.stackoverflow.co/2025/technology/" target="_blank" rel="noopener noreferrer">Stack Overflow Developer Survey 2025</a> y análisis de ofertas de empleo de 2026.</p></section>"#,
        e(OTRAS_BASES)
    );
    o
}

fn caso_paqueteria() -> String {
    let mut o = String::from(r#"<section id="punto-de-recojo" class="contenedor seccion">"#);
    o.push_str(
        r#"<p class="sobre" data-anim>Proyecto destacado · diciembre 2026</p><h2 class="titulo plano" data-anim>Punto de recojo: control de paquetes</h2><p class="sub" data-anim>Una app para que un punto de recojo en La Paz y El Alto sepa dónde está cada paquete, quién lo recoge y cuánto se cobró.</p>"#,
    );
    o.push_str(
        r#"<div class="caso" data-anim><div class="capturas"><figure class="captura"><img src="/projects/punto-de-recojo.png" alt="Panel de la paquetería con la lista de paquetes pendientes, código, estado, días y botones de acción" width="2000" height="1280" loading="lazy"></figure><figure class="captura movil"><img src="/projects/punto-de-recojo-cliente.png" alt="Vista del cliente en el celular, con el código para recoger su paquete" width="780" height="1520" loading="lazy"></figure></div>
<p class="pie-captura">Capturas del modo de demostración, con paquetes y personas de ejemplo: el panel de la paquetería (computador) y la vista del cliente (celular).</p><div class="bloques">"#,
    );
    for (t, tx) in BLOQUES_PAQUETERIA {
        let _ = write!(o, "<div><h3>{}</h3><p>{}</p></div>", e(t), e(tx));
    }
    let _ = write!(
        o,
        r#"</div><div class="fila-acciones">{}{}</div><p class="nota">La app publicada pide iniciar sesión: el panel de la paquetería es para el personal del punto.</p></div></section>"#,
        etiquetas(ETIQUETAS_PAQUETERIA),
        boton(APP_PAQUETERIA, "Abrir la app", "enlace", true)
    );
    o
}

fn proyectos() -> String {
    let destacados: Vec<&Proyecto> = PROYECTOS.iter().filter(|p| p.destacado).collect();
    let resto: Vec<&Proyecto> = PROYECTOS.iter().filter(|p| !p.destacado).collect();
    let mut o = String::from(r#"<section id="proyectos" class="contenedor seccion">"#);
    let _ = write!(
        o,
        r#"<h2 class="titulo" data-anim>{}Proyectos personales</h2><p class="sub" data-anim>Doce aplicaciones desplegadas en Vercel, con código público en GitHub.</p>"#,
        icono("codigo", "ico-t")
    );
    o.push_str(r#"<h3 class="grupo" data-anim><span>Destacados</span><span class="regla"></span></h3><div class="rejilla-2">"#);
    for p in destacados {
        let _ = write!(
            o,
            r#"<article class="proy" data-anim><a class="miniatura" href="{}" target="_blank" rel="noopener noreferrer" aria-label="Abrir la demo de {}"><img alt="Panel de {}" src="{}" width="640" height="400" loading="lazy"></a><div class="cuerpo"><div class="cab-proy"><h4><span class="color" style="background:{}" aria-hidden="true"></span>{}</h4><span class="fecha">{}</span></div><p class="desc">{}</p><p class="ctx">{}</p>{}<div class="botones">{}{}</div></div></article>"#,
            e(p.demo),
            e(p.titulo),
            e(p.titulo),
            e(p.imagen.unwrap_or("")),
            p.color,
            e(p.titulo),
            e(p.periodo),
            e(p.descripcion),
            e(p.contexto),
            etiquetas(p.etiquetas),
            boton(p.demo, "Demo", "enlace", true),
            boton(&format!("{GH}{}", p.repo), "Código", "github", false)
        );
    }
    let _ = write!(
        o,
        r#"</div><h3 class="grupo" data-anim><span>Más proyectos</span><span class="regla"></span><span class="cuenta">{}</span></h3><ul class="lista">"#,
        resto.len()
    );
    for p in resto {
        let _ = write!(
            o,
            r#"<li class="fila-proy" data-anim><div><h4><span class="color" style="background:{}" aria-hidden="true"></span>{} <span class="fecha">{}</span></h4><p class="desc chico">{}</p>{}</div><div class="botones">{}{}</div></li>"#,
            p.color,
            e(p.titulo),
            e(p.periodo),
            e(p.descripcion),
            etiquetas(p.etiquetas),
            boton(p.demo, "Demo", "enlace", true),
            boton(&format!("{GH}{}", p.repo), "Código", "github", false)
        );
    }
    o.push_str(r#"</ul><p class="nota" data-anim>Cada demo muestra en su pantalla de acceso un usuario de prueba. Las empresas y personas de los datos de ejemplo son ficticias.</p></section>"#);
    o
}

fn experiencia() -> String {
    let mut o = String::from(r#"<section id="experiencia" class="contenedor seccion">"#);
    let _ = write!(o, r#"<h2 class="titulo" data-anim>{}Experiencia profesional</h2><ol class="linea-tiempo" data-linea>"#, icono("maletin", "ico-t"));
    for emp in EXPERIENCIA {
        let varios = emp.puestos.len() > 1;
        let _ = write!(
            o,
            r#"<li data-anim><span class="marca"></span><div class="exp"><div class="exp-cab"><h3>{}</h3><time>{}</time></div><p class="suave chico">{}</p><div class="puestos">"#,
            e(emp.nombre),
            e(emp.periodo),
            e(emp.lugar)
        );
        for pu in emp.puestos {
            let clase = if varios { "puesto con-borde" } else { "puesto" };
            let fecha = if varios { format!(r#"<span class="suave chico">{}</span>"#, e(pu.fecha)) } else { String::new() };
            let _ = write!(o, r#"<div class="{clase}"><div class="exp-cab"><h4>{}</h4>{fecha}</div><ul class="puntos">"#, e(pu.titulo));
            for pt in pu.puntos {
                let _ = write!(o, "<li><span class=\"vineta\"></span><span>{}</span></li>", e(pt));
            }
            o.push_str("</ul>");
            if let Some(en) = &pu.enlace {
                let _ = write!(o, r#"<p class="chico"><a class="enlace" href="{}" target="_blank" rel="noopener noreferrer">{} →</a></p>"#, e(en.url), e(en.texto));
            }
            o.push_str("</div>");
        }
        o.push_str("</div></div></li>");
    }
    o.push_str("</ol></section>");

    // Atención al cliente
    o.push_str(r#"<section id="atencion" class="contenedor seccion">"#);
    let _ = write!(o, r#"<h2 class="titulo" data-anim>{}Atención al cliente</h2>"#, icono("perfil", "ico-t"));
    for (nombre, fecha) in ATENCION {
        let _ = write!(
            o,
            r#"<div class="caja" data-anim><div class="exp-cab"><h3>{}</h3><time>{}</time></div><p class="suave">Atención al cliente, en paralelo a mis estudios.</p><p class="suave">Limpieza, mantenimiento y atención al cliente.</p></div>"#,
            e(nombre),
            e(fecha)
        );
    }
    o.push_str("</section>");
    o
}

fn habilidades() -> String {
    let mut o = String::from(r#"<section id="habilidades" class="contenedor seccion">"#);
    let _ = write!(o, r#"<h2 class="titulo" data-anim>{}Habilidades técnicas</h2><dl class="habil">"#, icono("codigo", "ico-t"));
    for (grupo, items) in HABILIDADES {
        let _ = write!(o, r#"<div data-anim><dt>{}</dt><dd>"#, e(grupo));
        for i in *items {
            let _ = write!(o, "<span>{}</span>", e(i));
        }
        o.push_str("</dd></div>");
    }
    o.push_str("</dl></section>");
    o
}

fn formacion() -> String {
    let mut o = String::from(r#"<section id="formacion" class="contenedor seccion">"#);
    let _ = write!(o, r#"<h2 class="titulo" data-anim>{}Formación y certificaciones</h2><div class="dos">"#, icono("perfil", "ico-t"));
    for (nombre, filas) in [("Educación", EDUCACION), ("Certificaciones y actividades", CERTIFICACIONES)] {
        let _ = write!(o, r#"<div data-anim><h3 class="mini">{}</h3><ul class="cajas">"#, e(nombre));
        for (t, d, f) in filas {
            let _ = write!(o, r#"<li class="caja chica"><div class="exp-cab"><b>{}</b><span class="suave chico">{}</span></div><p class="suave">{}</p></li>"#, e(t), e(f), e(d));
        }
        o.push_str("</ul></div>");
    }
    o.push_str(r#"</div><p class="suave" data-anim><b class="tinta">Idiomas:</b> Español, nativo · Inglés, intermedio.</p></section>"#);
    o
}

fn contacto() -> String {
    let mut o = String::from(r#"<section id="contacto" class="contenedor seccion"><div class="contacto" data-anim><p class="sobre">Contacto</p><h2>¿Tienes un proyecto o una vacante?</h2><p class="suave">Escríbeme y te respondo. Disponibilidad inmediata, en modalidad remota o presencial en La Paz / El Alto.</p><div class="acciones centro">"#);
    let _ = write!(
        o,
        r#"<a class="boton principal redondo" href="mailto:{CORREO}">{}{CORREO}</a>"#,
        icono("correo", "ico")
    );
    o.push_str(&pastilla(WHATSAPP, "WhatsApp", None));
    o.push_str(&pastilla(LINKEDIN, "LinkedIn", Some("linkedin")));
    o.push_str(&pastilla("/cv.pdf", "Descargar CV", None));
    o.push_str("</div></div></section>");
    o
}

fn pie() -> String {
    format!(
        r#"<footer class="contenedor pie-pagina"><span>&copy; 2026 Pedro Abad Chacolla Espinoza. La Paz, Bolivia. Sitio generado con Rust.</span><ul><li><a href="mailto:{CORREO}">{CORREO}</a></li><li><a href="{LINKEDIN}">LinkedIn</a></li><li><a href="{GITHUB}">GitHub</a></li></ul></footer>"#
    )
}

pub fn pagina() -> String {
    let titulo = "Pedro Chacolla — Programmer | La Paz, Bolivia";
    let descripcion = "Pedro Abad Chacolla, programmer from La Paz, Bolivia. Web applications end to end with TypeScript/Next.js, Java/Spring Boot and Python/FastAPI. 13 applications online.";
    format!(
        r##"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{titulo}</title>
<meta name="description" content="{descripcion}">
<meta name="theme-color" content="#0a0f1f">
<meta property="og:type" content="website">
<meta property="og:title" content="{titulo}">
<meta property="og:description" content="{descripcion}">
<meta property="og:image" content="/projects/punto-de-recojo.png">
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
{cab}
<main>
{hero}
{enfoque}
{caso}
{proyectos}
{experiencia}
{habilidades}
{formacion}
{contacto}
</main>
{pie}
<script src="/app.js" defer></script>
</body>
</html>
"##,
        cab = cabecera(),
        hero = hero(),
        enfoque = enfoque(),
        caso = caso_paqueteria(),
        proyectos = proyectos(),
        experiencia = experiencia(),
        habilidades = habilidades(),
        formacion = formacion(),
        contacto = contacto(),
        pie = pie(),
    )
}
