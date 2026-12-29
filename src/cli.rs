// Flags y subcomandos con clap derive. Uso inválido: clap sale con 2.
use crate::{
    config::url_arg,
    sunat::{digits, rate},
};
use clap::{Parser, Subcommand};

/// Tipo de cambio SUNAT y simulación USD <-> PEN
#[derive(Parser)]
#[command(version, about, args_conflicts_with_subcommands = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Cmd>,
    /// Monto a simular: N o N.N, mayor que 0
    #[arg(long, value_name = "MONTO", default_value = "100", value_parser = amount)]
    pub simulate: f64,
    /// Imprime solo la fila del CSV: sunat_date,buy,sell
    #[arg(long, conflicts_with = "simulate")]
    pub oneline: bool,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// Guarda la URL a consultar en ~/.config/xr/url (XR_URL del entorno tiene prioridad)
    Setup {
        /// URL http://, https:// o file://. Sin --url ni --default la pide por stdin
        #[arg(long, value_parser = url_arg)]
        url: Option<String>,
        /// Vuelve toda la configuración a su default (URL: SUNAT)
        #[arg(long, conflicts_with = "url")]
        default: bool,
    },
}

// N o N.N y > 0: sin parse() directo, que acepta "1e3", "inf", "+5"
fn amount(s: &str) -> Result<f64, String> {
    match s.parse::<f64>() {
        Ok(a) if (digits(s) || rate(s)) && a > 0.0 => Ok(a),
        _ => Err("se espera N o N.N mayor que 0".into()),
    }
}
