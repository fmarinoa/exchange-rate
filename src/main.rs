// xr: tipo de cambio SUNAT + simulación USD <-> PEN. No toca el CSV: eso es scripts/record.sh. Ver README.md.
mod cli;
mod config;
mod sunat;

use clap::Parser;
use cli::{Cli, Cmd};
use std::process::exit;

fn die(code: i32, msg: String) -> ! {
    eprintln!("xr: {msg}");
    exit(code)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Cli {
        command,
        simulate: amount,
        oneline,
    } = Cli::parse();
    if let Some(Cmd::Setup { url, default }) = command {
        config::setup(url, default);
        return Ok(());
    }
    let url = config::url();
    let raw = sunat::get(&url)
        .await
        .unwrap_or_else(|e| die(1, format!("{url}: {e}")));
    let [date, buy, sell] = sunat::parse(&raw)
        .unwrap_or_else(|| die(1, format!("respuesta inesperada de {url}: {raw}")));

    if oneline {
        // fila del CSV (sunat_date,buy,sell) para record.sh
        println!("{date},{buy},{sell}");
        return Ok(());
    }
    println!("SUNAT {date}  buy {buy}  sell {sell}");
    // ponytail: f64, ok para simular; pasar a centavos enteros si se usa para dinero real
    let (b, s): (f64, f64) = (buy.parse()?, sell.parse()?);
    println!("{amount:.2} USD -> {:.2} PEN", amount * b);
    println!("{amount:.2} PEN -> {:.2} USD", amount / s);
    Ok(())
}
