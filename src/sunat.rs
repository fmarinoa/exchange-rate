// Fuente SUNAT: descarga y valida la fila. El endpoint no está documentado: validar antes de usar.
use std::fs;

pub const URL: &str = "https://www.sunat.gob.pe/a/txt/tipoCambio.txt";

pub fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

// N.N (tasas SUNAT)
pub fn rate(s: &str) -> bool {
    matches!(s.split_once('.'), Some((i, f)) if digits(i) && digits(f))
}

// cuerpo sin \r\n; file:// solo para check.sh: fetch no lo soporta
pub async fn get(url: &str) -> Result<String, String> {
    let body = match url.strip_prefix("file://") {
        Some(path) => fs::read_to_string(path).map_err(|e| e.to_string()),
        None => fetch::HttpClient::new_tokio()
            .get(url)
            .fetch_text_body()
            .await
            .map_err(|e| e.to_string()),
    }?;
    Ok(body.replace(['\r', '\n'], ""))
}

// dd/mm/yyyy|N.N|N.N| -> [fecha, compra, venta] como texto: --oneline los imprime tal cual (3.450 no pasa a 3.45)
pub fn parse(raw: &str) -> Option<[&str; 3]> {
    match raw.split('|').collect::<Vec<_>>()[..] {
        [d, b, s, ""]
            if d.split('/').map(str::len).eq([2, 2, 4])
                && d.split('/').all(digits)
                && rate(b)
                && rate(s) =>
        {
            Some([d, b, s])
        }
        _ => None,
    }
}
