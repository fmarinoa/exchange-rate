// Tipo de cambio SUNAT + simulación USD <-> PEN. No toca el CSV: eso es record.sh. Ver README.md.
use std::{env, fs, process::exit};

fn die(code: i32, msg: String) -> ! {
    eprintln!("xr: {msg}");
    exit(code)
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

// N.N (tasas SUNAT)
fn rate(s: &str) -> bool {
    matches!(s.split_once('.'), Some((i, f)) if digits(i) && digits(f))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut oneline, mut amount) = (false, "100".to_string());
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--oneline" => oneline = true,
            "--simulate" => amount = args.next().unwrap_or_default(),
            _ => die(2, format!("argumento desconocido: {a} (uso: xr [--simulate MONTO] [--oneline])")),
        }
    }
    let url = env::var("XR_URL").unwrap_or("https://www.sunat.gob.pe/a/txt/tipoCambio.txt".into());

    // N o N.N y > 0: sin parse() directo, que acepta "1e3", "inf", "+5"
    if !(digits(&amount) || rate(&amount)) || amount.parse::<f64>()? <= 0.0 {
        die(2, format!("monto inválido: {amount}"));
    }

    // file:// solo para check.sh: fetch no lo soporta
    let body = match url.strip_prefix("file://") {
        Some(path) => fs::read_to_string(path).map_err(|e| e.to_string()),
        None => fetch::HttpClient::new_tokio().get(url.as_str()).fetch_text_body().await.map_err(|e| e.to_string()),
    };
    let raw: String = body.unwrap_or_else(|e| die(1, format!("{url}: {e}"))).replace(['\r', '\n'], "");
    // dd/mm/yyyy|N.N|N.N| : el endpoint no está documentado, validar antes de usar
    let [date, buy, sell] = match raw.split('|').collect::<Vec<_>>()[..] {
        [d, b, s, ""] if d.split('/').map(str::len).eq([2, 2, 4]) && d.split('/').all(digits) && rate(b) && rate(s) => [d, b, s],
        _ => die(1, format!("respuesta inesperada de {url}: {raw}")),
    };

    if oneline {
        // fila del CSV (sunat_date,buy,sell) para record.sh
        println!("{date},{buy},{sell}");
        return Ok(());
    }
    println!("SUNAT {date}  buy {buy}  sell {sell}");
    // ponytail: f64, ok para simular; pasar a centavos enteros si se usa para dinero real
    let (a, b, s): (f64, f64, f64) = (amount.parse()?, buy.parse()?, sell.parse()?);
    println!("{a:.2} USD -> {:.2} PEN", a * b);
    println!("{a:.2} PEN -> {:.2} USD", a / s);
    Ok(())
}
