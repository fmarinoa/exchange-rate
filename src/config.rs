// Config de `xr setup` en $XDG_CONFIG_HOME/xr/url (o ~/.config/xr/url).
use crate::{die, sunat};
use std::{env, fs, io, path::PathBuf, process::exit};

pub fn url_arg(s: &str) -> Result<String, String> {
    let prefixes = ["http://", "https://", "file://"];
    match prefixes
        .iter()
        .any(|p| s.strip_prefix(p).is_some_and(|r| !r.is_empty()))
    {
        true if !s.contains(char::is_whitespace) => Ok(s.into()),
        _ => Err(format!("Se esperaba {} sin espacios", prefixes.join(", "))),
    }
}

fn path() -> PathBuf {
    let home = || {
        PathBuf::from(env::var_os("HOME").unwrap_or_else(|| die(1, "HOME no definido".into())))
            .join(".config")
    };
    env::var_os("XDG_CONFIG_HOME")
        .filter(|d| !d.is_empty())
        .map_or_else(home, PathBuf::from)
        .join("xr/url")
}

fn saved() -> Option<String> {
    Some(fs::read_to_string(path()).ok()?.trim().to_string()).filter(|s| !s.is_empty())
}

// XR_URL del entorno > URL guardada con `xr setup` > SUNAT
pub fn url() -> String {
    env::var("XR_URL")
        .ok()
        .or_else(saved)
        .unwrap_or(sunat::URL.into())
}

pub fn setup(url: Option<String>, default: bool) {
    let path = path();
    if env::var_os("XR_URL").is_some() {
        eprintln!("xr: aviso: XR_URL del entorno tiene prioridad sobre la URL guardada");
    }
    if default {
        if let Err(e) = fs::remove_file(&path).or_else(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                Ok(())
            } else {
                Err(e)
            }
        }) {
            die(1, format!("{}: {e}", path.display()));
        }
        println!("URL: {} (default)", sunat::URL);
        return;
    }
    let url = url.unwrap_or_else(|| {
        eprint!("URL [{}]: ", saved().as_deref().unwrap_or(sunat::URL));
        let mut line = String::new();
        io::stdin()
            .read_line(&mut line)
            .unwrap_or_else(|e| die(1, format!("stdin: {e}")));
        match line.trim() {
            "" => {
                println!("sin cambios");
                exit(0)
            }
            s => url_arg(s).unwrap_or_else(|e| die(2, format!("URL inválida: {e}"))),
        }
    });
    let dir = path.parent().expect("path() termina en xr/url");
    fs::create_dir_all(dir)
        .and_then(|_| fs::write(&path, format!("{url}\n")))
        .unwrap_or_else(|e| die(1, format!("{}: {e}", path.display())));
    println!("URL guardada en {}: {url}", path.display());
}
