//! Generador del portafolio: lee el contenido de `datos.rs`, arma el HTML en `vista.rs`
//! y escribe el sitio estático en `dist/`.
//!
//!   cargo run                    genera dist/
//!   cargo run -- servir [puerto] genera dist/ y lo sirve en http://127.0.0.1:4321
//!
//! Sin dependencias: solo la biblioteca estándar de Rust.

mod datos;
mod vista;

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

fn generar() -> std::io::Result<()> {
    let dist = base().join("dist");
    let dist = dist.as_path();
    if dist.exists() {
        fs::remove_dir_all(dist)?;
    }
    fs::create_dir_all(dist)?;
    let copiados = copiar_dir(&base().join("public"), dist)?;
    fs::write(dist.join("index.html"), vista::pagina())?;
    fs::write(dist.join("estilos.css"), ESTILOS)?;
    fs::write(dist.join("app.js"), SCRIPT)?;
    fs::write(dist.join("robots.txt"), "User-agent: *\nAllow: /\n")?;
    println!("Sitio generado en dist/ ({copiados} archivos copiados de public/ más 4 generados)");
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
