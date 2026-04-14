# Blackjack

Un juego de Blackjack simple implementado en Rust. Juega contra el dealer en la terminal.

## Descripción

Este proyecto es una implementación básica del juego de cartas Blackjack (21). El jugador compite contra el dealer, tratando de obtener una puntuación lo más cercana posible a 21 sin pasarse.

### Reglas del Juego

- **Objetivo**: Obtener una puntuación más alta que el dealer sin exceder 21.
- **Cartas**: Las cartas numéricas valen su número, J/Q/K valen 10, y el As vale 11 (o 1 si te pasas).
- **Turnos**:
  - El jugador pide cartas hasta decidir plantarse.
  - El dealer pide cartas hasta alcanzar al menos 17.
- **Ganar**: Si tu puntuación es mayor que la del dealer o el dealer se pasa, ganas. Si empatas, es empate. De lo contrario, pierdes.

## Instalación

### Requisitos

- [Rust](https://www.rust-lang.org/) instalado (versión 1.70 o superior recomendada).
- Cargo (viene con Rust).

### Pasos

1. Clona el repositorio:
   ```bash
   git clone https://github.com/JaviMGG/blackjack
   cd blackjack
   ```

2. Construye el proyecto en instalalo en tu linux:
   ```bash
   cargo build --release
   cargo install --path .
   ```

3. Ejecuta el juego en el terminal:
   ```bash
   blackjack
   ```
   O directamente:
   ```bash
   cargo run
   ```

## Uso

Al ejecutar el programa, se barajará un mazo y se repartirán las cartas iniciales. Sigue las instrucciones en pantalla:

- Responde "s" para pedir otra carta.
- Responde "n" para plantarte.

El dealer jugará automáticamente después.

## Dependencias

- `rand` (0.8): Para barajar el mazo y generar números aleatorios.

## Contribución

Si quieres contribuir:
1. Haz un fork del repositorio.
2. Crea una rama para tu feature.
3. Envía un pull request.

## Licencia

Este proyecto está bajo la licencia MIT. Consulta el archivo LICENSE para más detalles.
