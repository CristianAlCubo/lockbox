# Changelog

Todos los cambios notables de lockbox se documentan aquí.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto
usa [Versionado Semántico](https://semver.org/lang/es/).

## [Unreleased]

### Added

- Este `CHANGELOG.md`. Las notas de cada release en GitHub se toman ahora de la sección de
  su versión, y el CI falla si la versión de `Cargo.toml` no tiene sección aquí.

## [0.2.0] - 2026-12-11

### Added

- **URL, IP o identificador del servicio.** Al crear y editar un secreto hay un campo
  propio que se guarda como el atributo estándar `url`, y el detalle lo muestra aparte
  como «Servicio».
- **Tecla `o`: abrir el servicio** con `xdg-open`, sin pedir contraseña porque no toca el
  valor. Una URL con esquema se respeta (`https`, `http`, `ssh`, `sftp`, `ftp`, `vnc`,
  `rdp`); una IP o `localhost` se abre con `http://` y un dominio con `https://`. Un
  identificador cualquiera (`mi-servicio`) se guarda y se busca, pero no se abre. Los
  esquemas `file:` y `javascript:` nunca se abren. Requiere `xdg-utils`.
- **Atributos genéricos editables** en secretos que ya existen, además de al crearlos.
  El `xdg:schema` de la aplicación que creó el secreto se conserva siempre y los
  atributos con espacios no se editan como texto, para no corromperlos.

### Changed

- Editar (`e`) abre ahora un formulario con URL/IP/ID, atributos y valor, en lugar de
  pedir solo el valor. Dejar el valor vacío significa no cambiarlo.
- El formulario de nuevo secreto (`n`) tiene el campo URL/IP/ID entre el nombre y los
  atributos.

## [0.1.0] - 2026-12-03

### Added

- Primera versión: interfaz de terminal para el llavero de Linux (Secret Service, el mismo
  que usa `secret-tool`) para buscar, copiar, ver, crear, editar el valor y borrar
  secretos.
- Búsqueda difusa por nombre, colección o atributos (`/`).
- Pide la contraseña de usuario cada vez que ves, copias, editas o borras un secreto.
- Vistas «Míos», «Sistema» y «Todos» (`Tab`): los secretos internos del escritorio y de
  las aplicaciones quedan aparte y no se pueden editar ni borrar desde aquí.
- El valor visible y el portapapeles se limpian a los 30 segundos.

### Changed

- La build `v0.1.0-build.2` renombró el proyecto de `llavero` a `lockbox` (el comando pasó
  a ser `lockbox`) y añadió la licencia MIT.

[Unreleased]: https://github.com/CristianAlCubo/lockbox/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/CristianAlCubo/lockbox/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/CristianAlCubo/lockbox/releases/tag/v0.1.0
