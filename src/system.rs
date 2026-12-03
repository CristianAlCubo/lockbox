//! Verificación de contraseña y portapapeles (procesos del sistema).
use anyhow::{Context, Result, bail};
use std::io::Write;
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
