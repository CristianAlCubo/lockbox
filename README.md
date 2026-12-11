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
- 🌐 **Abre el servicio:** guarda la URL, IP o identificador en el atributo estándar `url` y ábrelo con `o`.
- 🏷️ **Atributos genéricos:** añade y edita tus propios `clave=valor` en cada secreto.
- ⏱️ **Limpieza automática:** portapapeles y valor visible duran 30 segundos.

<div align="center">
<img src="assets/password.png" alt="Diálogo de contraseña antes de copiar" width="800">
</div>

> [!IMPORTANT]
> La contraseña solo protege el acceso **desde lockbox**. Otros programas de tu sesión
> pueden seguir leyendo el llavero.

## 📦 Instalación

Requiere Linux x86_64 con Wayland, un servicio de llavero (por ejemplo GNOME Keyring),
`wl-clipboard`, `xdg-utils` (para `o`) y `unix_chkpwd` (parte de PAM).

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
| `o` | Abrir la `url` del secreto (no pide contraseña) |
| `n` / `e` / `d` | Nuevo / editar / borrar |
| `Tab` | Cambiar vista: Míos, Sistema, Todos |
| `r` / `q` | Recargar / salir |

## 🏷️ URL y atributos

Cada secreto tiene un nombre, un valor y atributos `clave=valor`. Al crear (`n`) o editar
(`e`) hay dos campos distintos:

- **URL/IP/ID:** se guarda como el atributo estándar `url`. Con `o` se abre con
  `xdg-open`: una URL con esquema se respeta (`https`, `http`, `ssh`, `sftp`, `ftp`, `vnc`,
  `rdp`); una IP o `localhost` usa `http://`; un dominio usa `https://`
  (`github.com/login`, `192.168.1.5:8080`). Un identificador cualquiera (`mi-servicio`) se
  guarda y se busca, pero no se abre.
- **Atributos:** los que quieras, `clave=valor` separados por espacios (`env=prod tier=1`).

Al editar, el valor vacío significa «no cambiarlo». El esquema (`xdg:schema`) de la
aplicación que creó el secreto se conserva siempre.

> [!WARNING]
> Otras aplicaciones buscan sus secretos **por sus atributos**. Cambiar o quitar los de un
> secreto que no creaste con lockbox puede impedir que esa aplicación lo encuentre. Si algún
> atributo tiene espacios, lockbox no lo edita como texto para no corromperlo.

## 📝 Cambios

Lo que cambia de una versión a otra está en el [CHANGELOG](CHANGELOG.md), y cada
[release](https://github.com/CristianAlCubo/lockbox/releases) muestra las notas de su versión.

## 🛠️ Desarrollo

```sh
cargo test
cargo test -- --ignored   # crea y borra un secreto de prueba en tu llavero
cargo clippy --all-targets -- -D warnings
```

Cada push a `main` que pasa las pruebas publica una release.

Cada cambio notable se anota en `CHANGELOG.md`, bajo `Unreleased` y en el formato de
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/). Al subir la versión, esa
sección se pasa a `## [X.Y.Z] - AAAA-MM-DD` y se añaden sus enlaces al final. El CI falla
si la versión de `Cargo.toml` no tiene su sección, y las notas de la release salen de ella
(`.github/scripts/release-notes.sh X.Y.Z` las muestra en local).

## 📄 Licencia

[MIT](LICENSE) © 2026 Cristian Cubillos
