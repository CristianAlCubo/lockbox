use crate::app::{App, Field, Mode, TIMEOUT, edited_attributes, new_attributes, parse_attributes};
use crate::store::{Entry, Store};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Terminal, backend::TestBackend};
use std::sync::Mutex;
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

fn type_text(app: &mut App, text: &str) {
    text.chars().for_each(|c| press(app, KeyCode::Char(c)));
}

#[test]
fn el_formulario_nuevo_oculta_el_valor_y_valida_atributos() {
    let mut app = fake();
    press(&mut app, KeyCode::Char('n'));
    type_text(&mut app, "nombre");
    press(&mut app, KeyCode::Tab);
    type_text(&mut app, "https://x.dev");
    press(&mut app, KeyCode::Tab);
    type_text(&mut app, "suelto");
    press(&mut app, KeyCode::Tab);
    type_text(&mut app, "zzqq");
    assert!(!screen(&app).contains("zzqq"));
    // Los atributos no son clave=valor: vuelve al campo de atributos.
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.mode, Mode::New(_, 2)));
}

#[test]
fn el_formulario_nuevo_rechaza_url_con_espacios_y_url_duplicada() {
    let mut app = fake();
    press(&mut app, KeyCode::Char('n'));
    press(&mut app, KeyCode::Tab);
    type_text(&mut app, "dos palabras");
    for _ in 0..3 {
        press(&mut app, KeyCode::Enter);
    }
    assert!(matches!(app.mode, Mode::New(_, 1)));

    assert_eq!(
        new_attributes("https://a.com", "url=https://b.com")
            .unwrap_err()
            .0,
        Field::Attributes
    );
    let attrs = new_attributes("  192.168.1.5:8080 ", "env=prod").unwrap();
    assert_eq!(attrs["url"], "192.168.1.5:8080");
    assert_eq!(attrs["env"], "prod");
    assert!(new_attributes("", "").unwrap().is_empty());
}

#[test]
fn editar_precarga_la_url_y_los_atributos_y_conserva_el_esquema() {
    let mut app = fake();
    app.entries[0].attributes.extend([
        ("url".into(), "github.com".into()),
        ("env".into(), "prod".into()),
        ("xdg:schema".into(), "org.remmina.Password".into()),
    ]);
    press(&mut app, KeyCode::Char('e'));
    press(&mut app, KeyCode::Char('o'));
    press(&mut app, KeyCode::Char('k'));
    press(&mut app, KeyCode::Enter);
    let Mode::Edit(fields, 0) = &app.mode else {
        panic!("debía abrir el editor");
    };
    assert_eq!(fields[0].as_str(), "github.com");
    assert_eq!(fields[1].as_str(), "env=prod");
    assert!(fields[2].is_empty());

    let entry = &app.entries[0];
    let attrs = edited_attributes(entry, "ssh://host", "env=dev tier=1").unwrap();
    assert_eq!(attrs["url"], "ssh://host");
    assert_eq!(attrs["tier"], "1");
    assert_eq!(
        attrs["xdg:schema"], "org.remmina.Password",
        "no se pierde el esquema"
    );
    // Vaciar la URL la quita.
    assert!(
        !edited_attributes(entry, "", "env=prod")
            .unwrap()
            .contains_key("url")
    );
}

#[test]
fn atributos_con_espacios_se_dejan_como_estan() {
    let mut entry = fake().entries.remove(0);
    entry.attributes.extend([
        ("nombre".into(), "mi servidor".into()),
        ("url".into(), "con espacios".into()),
    ]);
    assert!(entry.generic_attributes_text().is_none());
    // El texto escrito se ignora; la URL sin tocar se acepta aunque tenga espacios.
    let attrs = edited_attributes(&entry, "con espacios", "otra=cosa").unwrap();
    assert_eq!(attrs, entry.attributes);
    // Pero una URL nueva con espacios no.
    assert!(edited_attributes(&entry, "nueva con espacios", "").is_err());
}

static OPENED: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[test]
fn la_tecla_o_abre_la_url_del_secreto_sin_pedir_contrasena() {
    let mut app = fake();
    app.open = |url| {
        OPENED.lock().unwrap().push(url.to_string());
        Ok(())
    };
    press(&mut app, KeyCode::Char('o'));
    assert!(app.message.contains("no tiene url"));

    app.entries[0]
        .attributes
        .insert("url".into(), "mi-servicio".into());
    press(&mut app, KeyCode::Char('o'));
    assert!(app.message.contains("no es una URL"));

    app.entries[0]
        .attributes
        .insert("url".into(), "192.168.1.5:3000/panel".into());
    press(&mut app, KeyCode::Char('o'));
    assert!(matches!(app.mode, Mode::List));
    assert_eq!(*OPENED.lock().unwrap(), ["http://192.168.1.5:3000/panel"]);
}

#[test]
fn el_detalle_muestra_la_url_aparte() {
    let mut app = fake();
    assert!(!screen(&app).contains("Servicio"));
    app.entries[0]
        .attributes
        .insert("url".into(), "github.com".into());
    app.entries[0]
        .attributes
        .insert("env".into(), "prod".into());
    let screen = screen(&app);
    assert!(screen.contains("Servicio: github.com"));
    assert!(screen.contains("env = prod"));
    assert!(!screen.contains("url = "));
}

#[test]
fn interpreta_la_url_ip_o_identificador() {
    use crate::system::service_url;
    for (given, expected) in [
        ("https://github.com/login", Some("https://github.com/login")),
        ("HTTP://Router.local/", Some("HTTP://Router.local/")),
        ("ssh://root@10.0.0.2", Some("ssh://root@10.0.0.2")),
        ("github.com", Some("https://github.com")),
        (
            "github.com/login?a=b#x",
            Some("https://github.com/login?a=b#x"),
        ),
        (
            "app.example.io:8443/x",
            Some("https://app.example.io:8443/x"),
        ),
        ("192.168.1.5", Some("http://192.168.1.5")),
        (
            "192.168.1.5:8080/panel",
            Some("http://192.168.1.5:8080/panel"),
        ),
        ("localhost:3000", Some("http://localhost:3000")),
        ("[::1]:8080/x", Some("http://[::1]:8080/x")),
        ("  github.com  ", Some("https://github.com")),
        // No se abren:
        ("mi-servicio", None),
        ("AWS producción", None),
        ("", None),
        ("file:///etc/passwd", None),
        ("javascript:alert(1)", None),
        ("-oProxyCommand=x", None),
        ("1.2.3", None),
        ("host:abc", None),
        ("host.com:99999999", None),
        ("::1", None),
        ("https://", None),
        ("a.com\nb.com", None),
    ] {
        assert_eq!(service_url(given).as_deref(), expected, "{given:?}");
    }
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
    // Atributos: la URL estándar y un genérico, sin perder el que ya tenía.
    let mut attrs = parse_attributes(&format!("lockbox_test={id} env=prod")).unwrap();
    attrs.insert("url".into(), "https://example.com/login".into());
    store.set_attributes(&path, &attrs).unwrap();
    let entry = store
        .list()
        .unwrap()
        .into_iter()
        .find(|e| e.label == id)
        .unwrap();
    store.delete(&path).unwrap();
    assert_eq!(first.unwrap().as_slice(), b"uno");
    assert_eq!(updated.unwrap().as_slice(), b"dos");
    // El llavero añade por su cuenta `xdg:schema`; lo demás debe quedar tal cual.
    let mut stored = entry.attributes.clone();
    stored.remove("xdg:schema");
    assert_eq!(stored, attrs);
    assert_eq!(entry.target(), Some("https://example.com/login"));
    assert!(store.list().unwrap().iter().all(|e| e.label != id));
}
