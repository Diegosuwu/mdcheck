use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// Acepta [texto](ruta "título") y [texto](<ruta con espacios>).
fn destino(texto: &str) -> Option<&str> {
    let texto = texto.trim_start();
    if let Some(resto) = texto.strip_prefix('<') {
        return resto.split_once('>').map(|(ruta, _)| ruta);
    }
    let mut nivel = 0;
    for (i, c) in texto.char_indices() {
        match c {
            '(' => nivel += 1,
            ')' if nivel == 0 => return Some(&texto[..i]),
            ')' => nivel -= 1,
            ' ' | '\t' if nivel == 0 => return Some(&texto[..i]),
            _ => {}
        }
    }
    None
}

fn enlaces(markdown: &str) -> Vec<(usize, String)> {
    let mut encontrados = Vec::new();
    let mut bloque = None;
    for (n, linea) in markdown.lines().enumerate() {
        let inicio = linea.trim_start();
        if let Some(marca) = bloque {
            if inicio.starts_with(marca) {
                bloque = None;
            }
            continue;
        }
        bloque = ["~~~", "```"].into_iter().find(|m| inicio.starts_with(m));
        if bloque.is_some() || linea.starts_with("    ") {
            continue;
        }
        // Los fragmentos entre acentos graves son ejemplos de código.
        for fragmento in linea.split('`').step_by(2) {
            for (i, _) in fragmento.match_indices("](") {
                if !fragmento[..i].contains('[') {
                    continue;
                }
                if let Some(url) = destino(&fragmento[i + 2..]) {
                    let ruta = url.split(['#', '?']).next().unwrap_or("");
                    if !ruta.is_empty() && !ruta.starts_with('/') && !ruta.contains(':') {
                        encontrados.push((n + 1, ruta.replace("%20", " ")));
                    }
                }
            }
        }
    }
    encontrados
}

fn revisar(ruta: &Path, rotos: &mut usize, revisados: &mut usize) -> io::Result<()> {
    if ruta.is_dir() {
        for entrada in fs::read_dir(ruta)? {
            let entrada = entrada?;
            let tipo = entrada.file_type()?;
            let archivo = entrada.path();
            if tipo.is_symlink() {
                continue;
            }
            if tipo.is_dir() {
                if matches!(
                    entrada.file_name().to_str(),
                    Some(".git" | "node_modules" | "target")
                ) {
                    continue;
                }
            } else if !tipo.is_file() || !archivo.to_string_lossy().to_lowercase().ends_with(".md")
            {
                continue;
            }
            revisar(&archivo, rotos, revisados)?;
        }
    } else {
        let contenido = fs::read_to_string(ruta)?;
        let base = ruta.parent().unwrap_or(Path::new("."));
        for (linea, destino) in enlaces(&contenido) {
            *revisados += 1;
            if !base.join(&destino).try_exists()? {
                println!("{}:{}  {}", ruta.display(), linea, destino);
                *rotos += 1;
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let ruta = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let (mut rotos, mut revisados) = (0, 0);
    if let Err(error) = revisar(&ruta, &mut rotos, &mut revisados) {
        eprintln!("{}: {error}", ruta.display());
        return ExitCode::from(2);
    }
    println!("Enlaces locales: {revisados} | Rotos: {rotos}");
    ExitCode::from(u8::from(rotos > 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imagenes_y_enlaces_con_titulo() {
        let md = "![foto](img/a%20b.png) [manual](docs/v2(ES).md#instalar \"leer\")";
        assert_eq!(
            enlaces(md),
            vec![(1, "img/a b.png".into()), (1, "docs/v2(ES).md".into())]
        );
    }

    #[test]
    fn ignora_ejemplos_y_sitios_externos() {
        let md = "[web](https://ejemplo.com) [inicio](#inicio) `[x](no)`\n~~~\n[x](no)\n~~~\n[sí](<mi ruta.md>)";
        assert_eq!(enlaces(md), vec![(5, "mi ruta.md".into())]);
    }
}
