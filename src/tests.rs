use crate::app::{App, Mode, TIMEOUT, parse_attributes};
use crate::store::{Entry, Store};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Terminal, backend::TestBackend};
use std::time::Instant;

fn press(app: &mut App, code: KeyCode) {
    app.key(KeyEvent::from(code));
}

fn screen(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
    terminal.draw(|f| crate::ui::draw(f, app)).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}

fn fake() -> App {
    let mut app = App::new(None);
    app.check = |p| Ok(p == "ok");
    app.entries = vec![Entry {
        path: "/x".into(),
        label: "Prueba".into(),
        collection: "Login".into(),
        attributes: Default::default(),
        locked: false,
    }];
    app
}

#[test]
fn toda_accion_sobre_un_secreto_pide_contrasena_cada_vez() {
    let mut app = fake();
    for key in [
        KeyCode::Enter,
        KeyCode::Char('y'),
        KeyCode::Char(' '),
        KeyCode::Char('e'),
        KeyCode::Char('d'),
    ] {
        for _ in 0..2 {
            press(&mut app, key);
            assert!(matches!(app.mode, Mode::Password(..)));
            press(&mut app, KeyCode::Esc);
        }
    }
}

#[test]
fn vistas_y_secretos_del_sistema_protegidos() {
    let mut app = fake();
    let mut internal = app.entries[0].clone();
    internal.label = "Chrome Safe Storage".into();
    internal.attributes.insert(
        "xdg:schema".into(),
        "chrome_libsecret_os_crypt_password_v2".into(),
    );
    app.entries.push(internal);
    assert_eq!(app.visible().len(), 1);
    assert_eq!(app.visible()[0].label, "Prueba");
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.visible()[0].label, "Chrome Safe Storage");
    for c in ['e', 'd'] {
        press(&mut app, KeyCode::Char(c));
        assert!(matches!(app.mode, Mode::List));
    }
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.visible().len(), 2);
}

#[test]
fn busqueda_con_barra_y_difusa() {
    let mut app = fake();
    press(&mut app, KeyCode::Char('/'));
    for c in "pba".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    assert_eq!(app.visible().len(), 1);
    press(&mut app, KeyCode::Char('z'));
    assert!(app.visible().is_empty());
    press(&mut app, KeyCode::Esc);
    assert!(app.query.is_empty() && !app.quit);
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char(' '));
    assert!(matches!(app.mode, Mode::Password(..)));
}

#[test]
fn contrasena_incorrecta_no_autoriza() {
    let mut app = fake();
    press(&mut app, KeyCode::Char('d'));
    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode, Mode::Password(_, p) if p.is_empty()));
    for c in "ok".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.mode, Mode::ConfirmDelete));
}

#[test]
fn la_contrasena_no_se_dibuja() {
    let mut app = fake();
    press(&mut app, KeyCode::Enter);
    for c in "zzqq".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    let screen = screen(&app);
    assert!(!screen.contains("zzqq"));
    assert!(screen.contains("••••"));
}

#[test]
fn atributos() {
    assert_eq!(parse_attributes("a=1 b=2").unwrap().len(), 2);
    assert!(parse_attributes("suelto").is_none());
}

#[test]
fn contrasena_falsa_rechazada_por_el_sistema() {
    assert!(!crate::system::check_password("no-es-la-clave-4f9a").unwrap());
}

#[test]
fn el_valor_visible_se_oculta_con_una_tecla_o_al_caducar() {
    let secret = || zeroize::Zeroizing::new(b"valor-visible".to_vec());
    let mut app = fake();
    app.revealed = Some((secret(), Instant::now()));
    assert!(screen(&app).contains("valor-visible"));
    press(&mut app, KeyCode::Char('d'));
    assert!(app.revealed.is_none() && matches!(app.mode, Mode::List));

    app.revealed = Some((secret(), Instant::now() - TIMEOUT));
    app.tick();
    assert!(app.revealed.is_none());
}

#[test]
fn el_formulario_nuevo_oculta_el_valor_y_valida_atributos() {
    let mut app = fake();
    press(&mut app, KeyCode::Char('n'));
    for (text, key) in [
        ("nombre", KeyCode::Tab),
        ("suelto", KeyCode::Tab),
        ("zzqq", KeyCode::Enter),
    ] {
        text.chars().for_each(|c| press(&mut app, KeyCode::Char(c)));
        if text != "zzqq" {
            press(&mut app, key);
        }
    }
    assert!(!screen(&app).contains("zzqq"));
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.mode, Mode::New(_, 1)));
}

#[test]
fn clasifica_los_secretos_del_sistema() {
    let mut entry = fake().entries.remove(0);
    for (schema, system) in [
        ("chrome_libsecret_os_crypt_password_v2", true),
        ("org.freedesktop.portal.Secret", true),
        ("org.gnome.OnlineAccounts", true),
        ("org.freedesktop.Secret.Generic", false),
        ("org.remmina.Password", false),
    ] {
        entry.attributes.insert("xdg:schema".into(), schema.into());
        assert_eq!(entry.is_system(), system, "{schema}");
    }
}

/// Usa el llavero real, solo con un secreto propio que borra al final.
#[test]
#[ignore = "escribe en el llavero de la sesión"]
fn ciclo_en_llavero_real() {
    let store = Store::open().unwrap();
    let id = format!("lockbox-test-{}", std::process::id());
    store
        .create(
            &id,
            &parse_attributes(&format!("lockbox_test={id}")).unwrap(),
            "uno",
        )
        .unwrap();
    let path = store
        .list()
        .unwrap()
        .into_iter()
        .find(|e| e.label == id)
        .unwrap()
        .path;
    let first = store.secret(&path);
    let updated = store
        .set_secret(&path, "dos")
        .and_then(|_| store.secret(&path));
    store.delete(&path).unwrap();
    assert_eq!(first.unwrap().as_slice(), b"uno");
    assert_eq!(updated.unwrap().as_slice(), b"dos");
    assert!(store.list().unwrap().iter().all(|e| e.label != id));
}
