# llavero

TUI en Rust para el llavero de Linux (Secret Service, el mismo que usa `secret-tool`).

- Pide tu contraseña de usuario cada vez que ves, copias, editas o borras un secreto.
- Separa tus secretos de los internos del sistema (`Tab`).
- El portapapeles se limpia a los 30 segundos.

> La contraseña solo protege el acceso desde esta aplicación. Otros programas de tu
> sesión pueden seguir leyendo el llavero.

## Requisitos

Linux x86_64 con Wayland, un servicio de llavero (por ejemplo GNOME Keyring),
`wl-clipboard` y `unix_chkpwd` (parte de PAM).

## Instalación

Descarga el archivo `.tar.gz` de [Releases](https://github.com/CristianAlCubo/llavero/releases),
comprueba su suma y copia el binario a tu `PATH`:

```sh
sha256sum -c llavero-*.sha256
tar -xzf llavero-*.tar.gz
install -m 755 llavero ~/.local/bin/
```

## Atajos

| Tecla | Acción |
|---|---|
| `↑` `↓`, `j` `k` | moverse |
| `/` | buscar (`Enter` fija el filtro, `Esc` lo borra) |
| `Enter`, `y`, `c` | copiar |
| `espacio`, `v` | ver |
| `n`, `e`, `d` | nuevo, editar, borrar |
| `Tab` | Míos, Sistema, Todos |
| `r`, `q` | recargar, salir |

## Desarrollo

```sh
cargo test
cargo test -- --ignored   # crea y borra un secreto de prueba en tu llavero
```
