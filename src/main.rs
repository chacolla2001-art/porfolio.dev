//! Generador del portafolio: lee el contenido de `datos.rs`, arma el HTML en `vista.rs`
//! y escribe el sitio estático en `dist/`.
//!
//!   cargo run                    genera dist/
//!   cargo run -- servir [puerto] genera dist/ y lo sirve en http://127.0.0.1:4321
//!
//! Sin dependencias: solo la biblioteca estándar de Rust.

mod datos;
mod logos;
mod qa;
mod vista;

use datos::{Idioma, PROYECTOS, SITIO};

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

/// Carpeta del proyecto: así funciona desde cualquier carpeta de trabajo.
fn base() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

const ESTILOS: &str = include_str!("../assets/estilos.css");
const SCRIPT: &str = include_str!("../assets/app.js");

fn copiar_dir(origen: &Path, destino: &Path) -> std::io::Result<u32> {
    fs::create_dir_all(destino)?;
    let mut n = 0;
    for entrada in fs::read_dir(origen)? {
        let entrada = entrada?;
        let ruta = entrada.path();
        let objetivo = destino.join(entrada.file_name());
        if ruta.is_dir() {
            n += copiar_dir(&ruta, &objetivo)?;
        } else {
            fs::copy(&ruta, &objetivo)?;
            n += 1;
        }
    }
    Ok(n)
}

fn escribir_pagina(dist: &Path, ruta: &str, html: String) -> std::io::Result<()> {
    let carpeta = dist.join(ruta.trim_matches('/'));
    fs::create_dir_all(&carpeta)?;
    fs::write(carpeta.join("index.html"), html)
}

fn generar() -> std::io::Result<()> {
    let dist = base().join("dist");
    let dist = dist.as_path();
    if dist.exists() {
        fs::remove_dir_all(dist)?;
    }
    fs::create_dir_all(dist)?;
    let copiados = copiar_dir(&base().join("public"), dist)?;

    // Inicio y una página por proyecto, en cada idioma
    let mut paginas = 0;
    for l in Idioma::TODOS {
        escribir_pagina(dist, l.inicio(), vista::inicio(l))?;
        paginas += 1;
        for i in 0..PROYECTOS.len() {
            escribir_pagina(dist, &l.proyecto(PROYECTOS[i].slug), vista::proyecto(l, i))?;
            paginas += 1;
        }
    }

    // Reportes de errores de cada proyecto, para importarlos en Jira
    fs::create_dir_all(dist.join("qa"))?;
    for q in qa::QA {
        fs::write(dist.join("qa").join(q.csv), qa::csv(q))?;
    }

    fs::write(dist.join("estilos.css"), ESTILOS)?;
    fs::write(dist.join("app.js"), SCRIPT)?;

    let mut mapa = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for ruta in vista::rutas() {
        mapa.push_str(&format!("  <url><loc>{SITIO}{ruta}</loc></url>\n"));
    }
    mapa.push_str("</urlset>\n");
    fs::write(dist.join("sitemap.xml"), mapa)?;
    fs::write(dist.join("robots.txt"), format!("User-agent: *\nAllow: /\nSitemap: {SITIO}/sitemap.xml\n"))?;
    println!("Sitio generado en dist/: {paginas} páginas, {copiados} archivos copiados de public/ y {} más", 4 + qa::QA.len());
    Ok(())
}

fn tipo(ruta: &Path) -> &'static str {
    match ruta.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "woff2" => "font/woff2",
        "pdf" => "application/pdf",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn atender(mut conexion: TcpStream) {
    let mut buf = [0u8; 4096];
    let Ok(n) = conexion.read(&mut buf) else { return };
    let peticion = String::from_utf8_lossy(&buf[..n]);
    let ruta = peticion.split_whitespace().nth(1).unwrap_or("/");
    let ruta = ruta.split(['?', '#']).next().unwrap_or("/");
    // Sin «..» ni rutas absolutas: solo se sirve lo que está dentro de dist/
    let limpia: PathBuf = Path::new(ruta)
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(p) => Some(p),
            _ => None,
        })
        .collect();
    let mut archivo = base().join("dist").join(&limpia);
    if archivo.is_dir() {
        archivo = archivo.join("index.html");
    }
    match fs::read(&archivo) {
        Ok(cuerpo) => {
            let cab = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                tipo(&archivo),
                cuerpo.len()
            );
            let _ = conexion.write_all(cab.as_bytes());
            let _ = conexion.write_all(&cuerpo);
        }
        Err(_) => {
            let cuerpo = "No encontrado";
            let _ = write!(
                conexion,
                "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                cuerpo.len(),
                cuerpo
            );
        }
    }
}

fn main() {
    if let Err(e) = generar() {
        eprintln!("No se pudo generar el sitio: {e}");
        std::process::exit(1);
    }
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("servir") {
        let puerto = args.get(2).and_then(|p| p.parse::<u16>().ok()).unwrap_or(4321);
        let escucha = TcpListener::bind(("127.0.0.1", puerto)).expect("no se pudo abrir el puerto");
        println!("Sirviendo dist/ en http://127.0.0.1:{puerto}");
        for conexion in escucha.incoming().flatten() {
            std::thread::spawn(move || atender(conexion));
        }
    }
}
