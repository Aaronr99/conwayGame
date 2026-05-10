# Conway Game

Implementacion simple del Juego de la Vida de Conway en Rust, usando `minifb` para abrir una ventana y dibujar una grilla de celdas.

## Descripcion

El proyecto muestra una matriz de celdas en una ventana. Cada celda puede estar viva o muerta:

- Celda viva: blanco.
- Celda muerta: negro.
- Grilla: gris oscuro.

La simulacion se calcula generacion por generacion siguiendo las reglas clasicas de Conway.

## Controles

- Click izquierdo: pinta una celda como viva.
- Enter: activa o pausa la simulacion.
- Escape: cierra la ventana.

El titulo de la ventana cambia entre:

- `CONWAY - DESACTIVADO`
- `CONWAY - ACTIVADO`

## Reglas de Conway

Para cada celda se cuentan sus vecinas vivas:

- Una celda viva con menos de 2 vecinas vivas muere por soledad.
- Una celda viva con 2 o 3 vecinas vivas sigue viva.
- Una celda viva con mas de 3 vecinas vivas muere por sobrepoblacion.
- Una celda muerta con exactamente 3 vecinas vivas nace.

## Requisitos

- Rust
- Cargo

La dependencia principal es:

```toml
minifb = "0.28.0"
```

## Ejecutar

Desde la raiz del proyecto:

```bash
cargo run
```

## Configuracion principal

En `src/main.rs` se definen las constantes principales:

```rust
const ANCHO_VENTANA: usize = 1600;
const ALTO_VENTANA: usize = 900;
const TAM_CELDA: usize = 10;
const TIEMPO_ACTUALIZACION: u64 = 100;
```

- `ANCHO_VENTANA`: ancho de la ventana en pixeles.
- `ALTO_VENTANA`: alto de la ventana en pixeles.
- `TAM_CELDA`: tamano de cada celda en pixeles.
- `TIEMPO_ACTUALIZACION`: tiempo entre generaciones en milisegundos.

## Estructura

```text
.
├── Cargo.toml
├── Cargo.lock
└── src
    └── main.rs
```

La funcion `main` se encarga de crear la ventana, leer input del mouse y teclado, actualizar el timer y dibujar la grilla.

La funcion `logica_conway_matriz` recibe la matriz actual y devuelve una nueva matriz con la siguiente generacion.
