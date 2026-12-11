//! Acceso al llavero mediante la Secret Service API (D-Bus).
use anyhow::{Context, Result};
use secret_service::EncryptionType;
use secret_service::blocking::{Item, SecretService};
use std::collections::{BTreeMap, HashMap};
use zeroize::Zeroizing;

/// Atributo estándar con la URL, IP o identificador del servicio al que pertenece el secreto.
pub const URL_KEY: &str = "url";
/// Atributo con el que otras apps clasifican sus secretos; nunca se toca al editar.
pub const SCHEMA_KEY: &str = "xdg:schema";

/// Datos visibles de un secreto. Nunca incluye el valor.
#[derive(Clone)]
pub struct Entry {
    pub path: String,
    pub label: String,
    pub collection: String,
    pub attributes: BTreeMap<String, String>,
    pub locked: bool,
}

impl Entry {
    /// URL, IP o identificador del servicio, si el secreto lo tiene.
    pub fn target(&self) -> Option<&str> {
        self.attributes
            .get(URL_KEY)
            .map(String::as_str)
            .filter(|t| !t.is_empty())
    }

    /// Atributos genéricos: todos menos la URL y el esquema.
    pub fn generic_attributes(&self) -> BTreeMap<String, String> {
        self.attributes
            .iter()
            .filter(|(k, _)| k.as_str() != URL_KEY && k.as_str() != SCHEMA_KEY)
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Los atributos genéricos como `clave=valor` separados por espacios.
    /// `None` si alguno no cabe en ese formato (espacios, valor vacío...): en ese caso
    /// no se pueden editar como texto sin corromperlos.
    pub fn generic_attributes_text(&self) -> Option<String> {
        let generic = self.generic_attributes();
        let fits = |s: &str| !s.is_empty() && !s.chars().any(char::is_whitespace);
        generic
            .iter()
            .all(|(k, v)| fits(k) && fits(v) && !k.contains('='))
            .then(|| {
                generic
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
    }

    /// Secretos internos del escritorio y de las apps, no creados por el usuario.
    pub fn is_system(&self) -> bool {
        const INTERNAL: [&str; 5] = [
            "chrome_libsecret_os_crypt",
            "_chrome_dummy",
            "org.freedesktop.portal.",
            "org.gnome.OnlineAccounts",
            "org.gnome.RemoteDesktop",
        ];
        self.attributes
            .get(SCHEMA_KEY)
            .is_some_and(|s| INTERNAL.iter().any(|p| s.starts_with(p)))
    }
}

pub struct Store {
    service: SecretService<'static>,
}

impl Store {
    pub fn open() -> Result<Self> {
        let service =
            SecretService::connect(EncryptionType::Dh).context("no se pudo conectar al llavero")?;
        Ok(Self { service })
    }

    pub fn list(&self) -> Result<Vec<Entry>> {
        let mut entries = Vec::new();
        for collection in self.service.get_all_collections()? {
            let name = collection.get_label().unwrap_or_default();
            for item in collection.get_all_items()? {
                entries.push(Entry {
                    path: item.item_path.to_string(),
                    label: item.get_label().unwrap_or_default(),
                    collection: name.clone(),
                    attributes: item
                        .get_attributes()
                        .unwrap_or_default()
                        .into_iter()
                        .collect(),
                    locked: item.is_locked().unwrap_or(true),
                });
            }
        }
        entries.sort_by_key(|e| e.label.to_lowercase());
        Ok(entries)
    }

    fn with_item<T>(&self, path: &str, f: impl FnOnce(&Item) -> Result<T>) -> Result<T> {
        for collection in self.service.get_all_collections()? {
            for item in collection.get_all_items()? {
                if item.item_path.as_str() == path {
                    if item.is_locked()? {
                        item.unlock()?;
                    }
                    return f(&item);
                }
            }
        }
        anyhow::bail!("el secreto ya no existe")
    }

    pub fn secret(&self, path: &str) -> Result<Zeroizing<Vec<u8>>> {
        self.with_item(path, |i| Ok(Zeroizing::new(i.get_secret()?)))
    }

    pub fn create(
        &self,
        label: &str,
        attributes: &BTreeMap<String, String>,
        secret: &str,
    ) -> Result<()> {
        let collection = self.service.get_default_collection()?;
        if collection.is_locked()? {
            collection.unlock()?;
        }
        let attrs: HashMap<&str, &str> = attributes
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        // replace = false: nunca sobrescribe un secreto existente.
        collection.create_item(label, attrs, secret.as_bytes(), false, "text/plain")?;
        Ok(())
    }

    pub fn set_secret(&self, path: &str, secret: &str) -> Result<()> {
        self.with_item(path, |i| Ok(i.set_secret(secret.as_bytes(), "text/plain")?))
    }

    /// Sustituye todos los atributos del secreto (los que falten se borran).
    pub fn set_attributes(&self, path: &str, attributes: &BTreeMap<String, String>) -> Result<()> {
        let attrs: HashMap<&str, &str> = attributes
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        self.with_item(path, |i| Ok(i.set_attributes(attrs)?))
    }

    pub fn delete(&self, path: &str) -> Result<()> {
        self.with_item(path, |i| Ok(i.delete()?))
    }
}
