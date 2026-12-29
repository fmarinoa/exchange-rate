# AGENTS.md

This file provides guidance to AI coding agents (Claude Code, Codex, etc.) when working with code in this repository.

Detalle funcional (regla de simulación, formato SUNAT, salida) en `README.md`. Aquí solo lo necesario para cambiar código sin romper nada.

## Comandos

```sh
./scripts/check.sh          # único test, sin red: compila y prueba target/release/xr + record.sh; imprime "ok" o "FAIL: <caso>"
cargo install --path .      # instala xr en ~/.cargo/bin; repetir tras cambiar el código
xr --simulate 250.50        # correr contra SUNAT real (solo `xr setup` escribe archivos)
```

- No hay lint configurado (`cargo clippy` está disponible).
- No hay forma de correr un caso aislado de `scripts/check.sh`. Para reproducir uno a mano, usar fixture:
  ```sh
  printf '21/11/2026|3.447|3.453|\n' > /tmp/f.txt
  XR_URL=file:///tmp/f.txt target/release/xr --oneline
  ./scripts/record.sh 21/11/2026,3.447,3.453 /tmp/h.csv
  ```
- `./scripts/record.sh` sin 2º argumento escribe en `history.csv` versionado (raíz, vía `$(dirname "$0")/..`). No commitear filas generadas localmente: ese archivo lo mantiene el bot de CI.

## Arquitectura

Dos piezas, separadas a propósito:

- **`xr`** (Rust, ~160 líneas en `src/`): consulta SUNAT, simula e imprime; `xr setup` guarda la URL. No lee ni escribe el CSV. Módulos simples, sin traits: `main.rs` (orquesta, simula, `die`), `cli.rs` (clap), `config.rs` (setup y precedencia de URL), `sunat.rs` (descarga y validación). Agregar un trait recién con una 2ª fuente real.
  1. Args con `clap` derive (`struct Cli`): `--simulate MONTO` (default `100`), `--oneline` (excluyente con `--simulate`), `--help`, `--version` y subcomando `setup` (`--url URL`, interactivo por stdin o `--default`). Uso inválido → `exit 2` (lo hace `clap`).
  2. Monto validado en `value_parser = amount` (`N` o `N.N`, > 0). No usar `f64` con el parser por defecto de `clap` ni `parse::<f64>` directo: aceptan `1e3`, `inf` y `+5`.
  3. URL: `XR_URL` > `$XDG_CONFIG_HOME/xr/url` (o `~/.config/xr/url`, escrito por `xr setup`) > SUNAT. GET con `fetch` (o `std::fs` si es `file://`) → quita `\r\n` → valida `dd/mm/yyyy|N.N|N.N|` → `exit 1` si falla.
  4. `--oneline`: imprime solo `sunat_date,buy,sell` (fila del CSV). Si no, simulación en `f64`: USD→PEN multiplica por `buy`, PEN→USD divide por `sell`. No invertir.
- **`scripts/record.sh ROW [CSV]`** (POSIX `sh` + awk): recibe la fila de `xr --oneline`.
  1. Valida `dd/mm/yyyy,N.N,N.N` → `exit 1` sin escribir CSV si falla.
  2. Imprime `ALERTA: venta X < mín 20 días Y` si `sell` < mínimo de las últimas 20 filas con otra fecha (estricto: valores repetidos de feriados no alertan; < 20 filas no alerta).
  3. Append idempotente: solo si `grep "^$date,"` no encuentra la fecha. El CSV guarda tasas, nunca simulaciones.

Contratos que `check.sh` y CI asumen:

- **Exit codes** de `xr`: `1` = red/respuesta inválida, `2` = uso inválido (monto, URL de `setup` o argumento). `record.sh`: `1` = fila inválida.
- **Inyección**: `XR_URL` (acepta `file://`, que se lee con `std::fs` porque `fetch` no lo soporta) y el 2º argumento de `record.sh`. `check.sh` depende de ambos; no hardcodear URL ni ruta. `XR_URL` debe seguir ganando a la URL guardada, y `check.sh` exporta `XDG_CONFIG_HOME` temporal para no tocar `~/.config`.
- **Formato de stdout**: `check.sh` hace match exacto de `^100.00 USD -> 344.70 PEN$`, de la salida de `--oneline` y de la línea `ALERTA`. El workflow dispara WhatsApp con `grep '^ALERTA'`. Cambiar el formato obliga a actualizar ambos.
- **`LC_ALL=C`** en `record.sh`: obligatorio; sin él awk usa coma decimal en locales `es_PE`.

## CI

`.github/workflows/update-exchange-rate.yml` (cron `0 16 * * 1-5` UTC = 11:00 Lima L-V + manual): instala con `cargo install --path . --locked` (sin cache), corre `./scripts/check.sh` (reusa ese build en `target/`), luego `row=$(xr --oneline)` y `./scripts/record.sh "$row"`, y commitea `history.csv` como `github-actions[bot]` solo si cambió. Si commiteó y hubo `ALERTA`, envía la fila + la alerta por WhatsApp (CallMeBot).

- Secrets `CALLMEBOT_PHONE`/`CALLMEBOT_APIKEY` solo por `env:`. Repo público: no imprimir la respuesta de CallMeBot (incluye el teléfono).
- CallMeBot responde 2xx aun con error: validar éxito con `grep 'Message queued'`, no con `curl -f`.

- `actions/checkout` está fijado por SHA (v7.0.1). Al actualizar, mantener pin por SHA con comentario de versión.
- Runner `ubuntu-latest`: trae Rust. No volver a `ubuntu-slim` sin instalar Rust: no lo trae, tiene 1 CPU y corta los jobs a los 15 min.

## Restricciones

- Rust (edition 2024) con los crates `fetch`, `tokio` y `clap` (derive; pedido explícito para el CLI). No agregar crates sin justificarlo: cada uno suma build en cada corrida de CI (sin cache). `Cargo.lock` va versionado.
- `record.sh` y `check.sh` siguen en POSIX `sh` + awk + grep: deben correr en macOS y en `dash`, sin bashisms (`[[ ]]`, arrays, `$'..'`).
- Mantener la validación de formato antes de usar la respuesta de SUNAT: el endpoint puede cambiar sin aviso.
- `f64` es aceptable solo para simular; si se usa para dinero real, pasar a centavos enteros (ver comentario en `src/main.rs`).
- Mensajes, docs y commits en español.
