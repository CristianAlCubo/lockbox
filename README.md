<div align="center">

# 🔐 lockbox

**Tu llavero de Linux, en la terminal.**

[![CI](https://github.com/CristianAlCubo/lockbox/actions/workflows/ci.yml/badge.svg)](https://github.com/CristianAlCubo/lockbox/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/CristianAlCubo/lockbox)](https://github.com/CristianAlCubo/lockbox/releases/latest)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-green.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-TUI-orange?logo=rust)

<img src="assets/main.png" alt="Lista de secretos de ejemplo y panel de detalle" width="800">

<sub>Capturas con datos inventados.</sub>

</div>

Una interfaz para el Secret Service (el mismo que usa `secret-tool`): busca, copia y
administra tus secretos sin recordar atributos ni comandos.

## ✨ Características

- 🔑 **Contraseña siempre:** la pide cada vez que ves, copias, editas o borras.
- 🙈 **Oculto por defecto:** el valor se lee solo cuando lo pides.
- 🧹 **Sin ruido:** tus secretos aparte de los internos del sistema.
- 🔎 **Búsqueda difusa** por nombre, colección o atributos.
- ⏱️ **Limpieza automática:** portapapeles y valor visible duran 30 segundos.

<div align="center">
<img src="assets/password.png" alt="Diálogo de contraseña antes de copiar" width="800">
</div>

> [!IMPORTANT]
> La contraseña solo protege el acceso **desde lockbox**. Otros programas de tu sesión
> pueden seguir leyendo el llavero.

## 📦 Instalación

Requiere Linux x86_64 con Wayland, un servicio de llavero (por ejemplo GNOME Keyring),
`wl-clipboard` y `unix_chkpwd` (parte de PAM).

Descarga el `.tar.gz` y su `.sha256` desde
[Releases](https://github.com/CristianAlCubo/lockbox/releases/latest) y ejecuta:

```sh
sha256sum -c lockbox-*.sha256
tar -xzf lockbox-*.tar.gz
install -Dm755 lockbox ~/.local/bin/lockbox
```

O compila desde el código:

```sh
cargo install --locked --git https://github.com/CristianAlCubo/lockbox
```

## ⌨️ Atajos

| Tecla | Acción |
|---|---|
| `↑` `↓` / `j` `k` | Moverse |
| `/` | Buscar (`Enter` fija el filtro, `Esc` lo borra) |
| `Enter` / `y` / `c` | Copiar |
| `espacio` / `v` | Ver |
| `n` / `e` / `d` | Nuevo / editar / borrar |
| `Tab` | Cambiar vista: Míos, Sistema, Todos |
| `r` / `q` | Recargar / salir |

## 🛠️ Desarrollo

```sh
cargo test
cargo test -- --ignored   # crea y borra un secreto de prueba en tu llavero
cargo clippy --all-targets -- -D warnings
```

Cada push a `main` que pasa las pruebas publica una release.

## 📄 Licencia

[MIT](LICENSE) © 2026 Cristian Cubillos
