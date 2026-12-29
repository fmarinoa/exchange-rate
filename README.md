# exchange-rate

Comando on-demand (`xr`) que consulta el tipo de cambio SUNAT y simula la conversión USD ⇄ PEN. Solo imprime (salvo `xr setup`, que guarda la URL a consultar): el histórico de tasas en CSV lo mantiene CI con `scripts/record.sh`.

## Stack

Rust (`src/`: `main.rs` orquesta, `cli.rs` flags, `config.rs` `xr setup`, `sunat.rs` fuente) con los crates [`fetch`](https://docs.rs/fetch) (Tokio + rustls) y [`clap`](https://docs.rs/clap) (flags con derive). `cargo install --path .` lo instala como binario `xr` en `~/.cargo/bin`, que rustup deja en el PATH. Cada corrida tarda ~70 ms.

`scripts/record.sh` (POSIX `sh` + awk) agrega la fila al CSV y calcula la alerta.

- **Requisito:** toolchain Rust (`rustup`) en macOS o Linux.

**Costo:** el tiempo total lo pone la red (~60 ms en el request a SUNAT) y el cómputo es una multiplicación, así que Rust no lo hace más rápido. Lo que agrega es toolchain, ~200 crates transitivos, un binario de ~7.5 MB y build (~40 s local, ~1 min en CI).

## Fuente

```
GET https://www.sunat.gob.pe/a/txt/tipoCambio.txt
21/11/2026|3.447|3.453|
```

Formato `fecha|compra|venta|`. El endpoint **no está documentado** como API: puede cambiar sin aviso, por eso se valida el formato antes de usarlo.

El valor es el promedio ponderado SBS del **día hábil anterior** (no es tiempo real): sábado, domingo y lunes muestran el cierre del viernes.

## Regla de simulación

La tasa se elige según **quién compra el dólar**:

| Operación | Tú… | Tasa | Fórmula |
|---|---|---|---|
| USD → PEN | vendes USD | **compra** (`buy`) | `PEN = USD × buy` |
| PEN → USD | compras USD | **venta** (`sell`) | `USD = PEN ÷ sell` |

Ejemplo con 21/11/2026, monto 100:

```
100.00 USD -> 344.70 PEN   (100 × 3.447)
100.00 PEN ->  28.96 USD   (100 ÷ 3.453)
```

> El tipo SUNAT es **referencial**. Bancos y casas de cambio aplican un spread mayor, así que el monto real será menor en ambos sentidos.

Redondeo a 2 decimales con `{:.2}` sobre `f64`. Sirve para simular, no para contabilidad.

## Uso

```sh
cargo install --path .   # compila (~40 s) e instala xr; repetir tras cambiar el código
xr                       # simula con monto 100 por defecto
xr --simulate 250.50     # monto a simular
xr --oneline             # solo la fila del CSV: sunat_date,buy,sell (no combina con --simulate)
xr --help                # uso y flags
xr setup --url URL       # guarda la URL a consultar en ~/.config/xr/url
xr setup                 # igual, pero la pide por stdin (Enter vacío: sin cambios)
xr setup --default       # vuelve toda la configuración a su default (URL de SUNAT)
```

Un argumento o monto inválido termina con `exit 2` y muestra el error de `clap`.

## Salida

**Terminal**

```
SUNAT 21/11/2026  buy 3.447  sell 3.453
100.00 USD -> 344.70 PEN
100.00 PEN -> 28.96 USD
```

**`--oneline`**

```
21/11/2026,3.447,3.453
```

**`record.sh`**: si `sell` es menor (estricto) que el mínimo de las últimas 20 filas del CSV con otra fecha, imprime una línea. Con menos de 20 filas no alerta.

```
ALERTA: venta 3.399 < mín 20 días 3.404
```

**CSV** `history.csv` (raíz del repo): histórico de tasas, una fila por `sunat_date`. `record.sh` crea el header si no existe; si la fecha ya está, no agrega nada.

```csv
sunat_date,buy,sell
21/11/2026,3.447,3.453
```

La simulación no se guarda: se recalcula con `buy`/`sell` y cualquier monto. `sunat_date` es la fecha que publica SUNAT: en fines de semana o feriados puede ser la del último día hábil.

Las filas 26/10/2026 a 20/11/2026 se cargaron desde la API del BCRP (series `PD04639PD`/`PD04640PD`, SBS compra/venta), asignando el valor SBS del día `d` a la fecha SUNAT del día hábil siguiente.

## Flujo

**`xr`**

1. `clap` (derive) lee `--simulate MONTO` (default `100`), `--oneline`, `--help` y `--version`. El monto pasa por un `value_parser` propio: `N` o `N.N` y > 0 (rechaza `1e3`, `inf`, `+5`, `.5`). Uso inválido: `exit 2`. `xr setup` guarda o borra la config y termina; no consulta SUNAT.
2. URL: `XR_URL` del entorno, si no la guardada con `xr setup`, si no la de SUNAT. GET con `fetch`: falla con HTTP ≥ 400. Defaults del crate: timeout de 10 s por intento, hasta 3 reintentos (5xx, 429, timeouts) y 30 s en total, sin contar la lectura del body. Si la URL es `file://…`, se lee con `std::fs` (`fetch` no soporta `file://`).
3. Quita `\r` y `\n`, luego valida `dd/mm/yyyy|N.N|N.N|`. Si falla el paso 2 o 3: mensaje a stderr y `exit 1`.
4. Con `--oneline` imprime `sunat_date,buy,sell`; si no, calcula e imprime la simulación.

**`record.sh ROW [CSV]`** (CSV por defecto: `history.csv` en la raíz del repo)

1. Valida `dd/mm/yyyy,N.N,N.N`. Si no, `exit 1` y **no escribe en el CSV** (para no ensuciar el histórico).
2. Compara `sell` contra el mínimo de las últimas 20 filas con otra fecha e imprime `ALERTA: …` si es menor.
3. Agrega la fila solo si `grep -q "^$date,"` no la encuentra.

## Configuración (env, opcional)

| Variable | Default | Uso |
|---|---|---|
| `XR_URL` | URL guardada con `xr setup`, o SUNAT | Override para el check (`file://` con fixture). Gana sobre la URL guardada |
| `XDG_CONFIG_HOME` | `~/.config` | Carpeta base de la config de `xr setup` (`xr/url`) |

## Estructura

```
exchange-rate/
├── README.md
├── Cargo.toml    # deps: fetch, tokio, clap
├── Cargo.lock
├── src/
│   ├── main.rs   # xr: orquesta y simula
│   ├── cli.rs    # flags y subcomandos (clap derive)
│   ├── config.rs # xr setup: URL en ~/.config/xr/url y precedencia
│   └── sunat.rs  # GET/file:// + validación de la fila SUNAT
├── scripts/
│   ├── record.sh # alerta + append idempotente al CSV
│   └── check.sh  # check de xr y record.sh, sin red
└── history.csv   # histórico versionado y actualizado por GitHub Actions
```

## Check

`scripts/check.sh` compila con `cargo build --release` y prueba `target/release/xr`: el código actual, no el `xr` instalado, que puede estar desactualizado. Con un fixture `21/11/2026|3.447|3.453|` vía `XR_URL=file://…` verifica:

- `xr` imprime `344.70 PEN` y `28.96 USD` por defecto, y `863.47 PEN` con `--simulate 250.50`
- `xr --oneline` imprime `21/11/2026,3.447,3.453`
- un fixture con formato inválido termina con `exit 1`
- `--simulate abc`, `--simulate 0`, `--simulate` sin valor, un argumento posicional y `--oneline` con `--simulate` o con `setup` terminan con `exit 2`
- `xr setup`: `--url` e interactivo guardan la URL, Enter vacío la mantiene, `XR_URL` del entorno le gana, `--default` borra la config, y una URL inválida termina con `exit 2`. Usa `XDG_CONFIG_HOME` temporal: no toca `~/.config`
- `record.sh`: dos corridas con la misma fecha dejan el CSV con header + 1 fila
- `record.sh`: alerta solo con 20 filas previas y `sell` menor al mínimo; sin alerta si hay menos filas o el mínimo es menor
- `record.sh`: una fila inválida termina con `exit 1` y no escribe en el CSV

```sh
./scripts/check.sh   # imprime "ok" o "FAIL: <caso>"
```

## GitHub Action

El workflow `.github/workflows/update-exchange-rate.yml` consulta SUNAT de lunes a viernes a las 16:00 UTC (11:00 Lima). Instala `xr` con `cargo install --path . --locked` (sin cache, ~1 min) y ejecuta el check sin red, que reusa ese build. Luego corre `row=$(xr --oneline)` y `./scripts/record.sh "$row"`, que agrega la tasa al CSV solo si la fecha aún no existe. También puede ejecutarse manualmente desde la pestaña **Actions**.

Si el commit agregó una fila y `record.sh` imprimió `ALERTA`, envía la fila y la alerta por WhatsApp con [CallMeBot](https://www.callmebot.com/). Requiere los secrets `CALLMEBOT_PHONE` y `CALLMEBOT_APIKEY`. CallMeBot responde 2xx aun con apikey inválida, así que el éxito se valida buscando `Message queued` en la respuesta; si no aparece, el job falla. La respuesta no se imprime porque incluye el teléfono y el repo es público.

Si no hay cambios, el workflow termina sin crear un commit vacío. `actions/checkout` está fijado a la versión exacta `v7.0.1` por SHA. El runner es `ubuntu-latest` porque trae Rust preinstalado. `ubuntu-slim` no lo trae, tiene 1 CPU y corta los jobs a los 15 min.

## Fuera de alcance

- **Otras monedas / tasas de casas de cambio:** solo USD SUNAT. El nombre `exchange-rate` deja espacio para esto si llega a hacer falta.
