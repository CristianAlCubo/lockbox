//! Verificación de contraseña y portapapeles (procesos del sistema).
use anyhow::{Context, Result, bail};
use std::io::Write;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::process::{Command, Stdio};
use zeroize::Zeroizing;

fn feed(cmd: &mut Command, data: &[u8]) -> Result<bool> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    child.stdin.take().context("sin stdin")?.write_all(data)?;
    Ok(child.wait()?.success())
}

/// Comprueba la contraseña de inicio de sesión con el ayudante de PAM.
pub fn check_password(password: &str) -> Result<bool> {
    if password.is_empty() || password.contains('\0') {
        return Ok(false);
    }
    let id = Command::new("/usr/bin/id").arg("-un").output()?;
    let user = String::from_utf8(id.stdout)?.trim().to_string();
    if user.is_empty() {
        bail!("no se pudo obtener el usuario");
    }
    let mut data = Zeroizing::new(password.as_bytes().to_vec());
    data.push(0);
    // Fedora y Arch lo tienen en /usr/bin; Debian y Ubuntu en /usr/sbin.
    let helper = [
        "/usr/bin/unix_chkpwd",
        "/usr/sbin/unix_chkpwd",
        "/sbin/unix_chkpwd",
    ]
    .into_iter()
    .find(|p| std::path::Path::new(p).exists())
    .context("no se encontró unix_chkpwd")?;
    feed(Command::new(helper).args([&user, "nonull"]), &data)
}

pub fn copy(secret: &[u8]) -> Result<()> {
    if !feed(
        Command::new("wl-copy").args(["--sensitive", "--type", "text/plain"]),
        secret,
    )? {
        bail!("wl-copy falló");
    }
    Ok(())
}

/// Vacía el portapapeles solo si todavía contiene lo que copiamos.
pub fn clear_if_ours(secret: &[u8]) {
    let current = Command::new("wl-paste")
        .arg("--no-newline")
        .stderr(Stdio::null())
        .output();
    if let Ok(out) = current
        && Zeroizing::new(out.stdout).as_slice() == secret
    {
        let _ = Command::new("wl-copy").arg("--clear").status();
    }
}

/// Esquemas que se entregan a `xdg-open`. Se excluyen a propósito `file:`, `javascript:`
/// y similares: el atributo puede haberlo escrito otro programa.
const OPENABLE: [&str; 7] = ["http", "https", "ftp", "sftp", "ssh", "vnc", "rdp"];

/// Convierte la URL, IP o identificador de un secreto en algo que se pueda abrir.
/// Con esquema (`https://…`) se respeta; sin él, una IP o `localhost` usa `http://` y un
/// dominio usa `https://`. Un identificador cualquiera («mi-servicio») no se abre.
pub fn service_url(target: &str) -> Option<String> {
    let t = target.trim();
    if t.is_empty() || t.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    if let Some((scheme, rest)) = t.split_once("://") {
        let known = OPENABLE.contains(&scheme.to_ascii_lowercase().as_str());
        return (known && !rest.is_empty()).then(|| t.to_string());
    }
    let end = t.find(['/', '?', '#']).unwrap_or(t.len());
    let (authority, tail) = t.split_at(end);
    let (host, port) = split_port(authority)?;
    let scheme = if host.parse::<Ipv4Addr>().is_ok()
        || host.eq_ignore_ascii_case("localhost")
        || host.starts_with('[')
    {
        "http"
    } else if is_domain(host) {
        "https"
    } else {
        return None;
    };
    Some(format!("{scheme}://{host}{port}{tail}"))
}

/// Separa `host` de `:puerto`; el puerto se devuelve con los dos puntos.
fn split_port(authority: &str) -> Option<(&str, &str)> {
    let valid_port = |p: &str| {
        let digits = p.strip_prefix(':').unwrap_or("");
        !digits.is_empty() && digits.len() <= 5 && digits.bytes().all(|b| b.is_ascii_digit())
    };
    if authority.parse::<Ipv6Addr>().is_ok() {
        // IPv6 sin corchetes: no admite puerto.
        return None;
    }
    if let Some(inner) = authority.strip_prefix('[') {
        let (addr, rest) = inner.split_once(']')?;
        addr.parse::<Ipv6Addr>().ok()?;
        let host_len = addr.len() + 2;
        return (rest.is_empty() || valid_port(rest))
            .then(|| (&authority[..host_len], &authority[host_len..]));
    }
    match authority.rsplit_once(':') {
        None => Some((authority, "")),
        Some((host, _)) if !host.contains(':') => {
            let port = &authority[host.len()..];
            valid_port(port).then_some((host, port))
        }
        _ => None,
    }
}

fn is_domain(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        // El último tramo es letras (.com, .io): así «1.2.3» no pasa por dominio.
        && labels.last().is_some_and(|t| t.len() >= 2 && t.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// Abre la URL con la aplicación predeterminada del escritorio, sin esperar a que termine.
pub fn open(url: &str) -> Result<()> {
    let mut child = Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("no se pudo ejecutar xdg-open")?;
    // Recoge el proceso al terminar para no dejar zombis.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
