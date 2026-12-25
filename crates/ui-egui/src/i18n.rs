//! Lightweight UI localization for Cubeo (English, French, Spanish, Esperanto).
//! Uses the system locale when no explicit choice is active.
use boxcraft_engine::Language;
use std::sync::atomic::{AtomicU8, Ordering};

/// Supported interface languages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lang {
    #[default]
    En = 0,
    Fr = 1,
    Es = 2,
    Eo = 3,
}

impl Lang {
    pub(crate) const ALL: [Self; 4] = [Self::En, Self::Fr, Self::Es, Self::Eo];

    #[cfg(test)]
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Eo => "eo",
        }
    }

    pub(crate) fn saved(self) -> Language {
        match self {
            Self::En => Language::En,
            Self::Fr => Language::Fr,
            Self::Es => Language::Es,
            Self::Eo => Language::Eo,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Eo => "Esperanto",
        }
    }

    pub(crate) fn from_locale(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase();
        let prefix = lower.split(['-', '_', '.']).next().unwrap_or("");
        match prefix {
            "fr" => Self::Fr,
            "es" => Self::Es,
            "eo" => Self::Eo,
            _ => Self::En,
        }
    }

    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Fr,
            2 => Self::Es,
            3 => Self::Eo,
            _ => Self::En,
        }
    }
}

/// Active language stored globally for immediate switching without threading state everywhere.
static CURRENT: AtomicU8 = AtomicU8::new(u8::MAX);

pub(crate) fn current() -> Lang {
    let raw = CURRENT.load(Ordering::Relaxed);
    if raw != u8::MAX {
        return Lang::from_u8(raw);
    }
    let detected = detect_system();
    CURRENT.store(detected as u8, Ordering::Relaxed);
    detected
}

pub(crate) fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

/// Follows the saved preference. `Auto` goes back to the computer's language.
pub(crate) fn apply(saved: Language) {
    match saved {
        Language::Auto => CURRENT.store(u8::MAX, Ordering::Relaxed),
        Language::En => set(Lang::En),
        Language::Fr => set(Lang::Fr),
        Language::Es => set(Lang::Es),
        Language::Eo => set(Lang::Eo),
    }
}

fn detect_system() -> Lang {
    // The tests read the interface by its English names, whatever language this computer is in.
    if cfg!(test) {
        return Lang::En;
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var)
            && !val.trim().is_empty()
        {
            return Lang::from_locale(&val);
        }
    }
    Lang::En
}

/// The text in the active language, or the English given when the table has no entry for it.
pub(crate) fn t(en: &str) -> &str {
    t_for(current(), en)
}

fn t_for(lang: Lang, en: &str) -> &str {
    static TABLE: std::sync::OnceLock<std::collections::HashMap<&str, [&str; 3]>> = std::sync::OnceLock::new();
    let column = match lang {
        Lang::En => return en,
        Lang::Fr => 0,
        Lang::Es => 1,
        Lang::Eo => 2,
    };
    let table = TABLE.get_or_init(|| super::i18n_table::TABLE.iter().copied().collect());
    table.get(en).map_or(en, |texts| texts[column])
}

#[test]
fn every_table_entry_is_unique_and_complete_in_the_three_languages() {
    let mut seen = std::collections::HashSet::new();
    for (en, texts) in super::i18n_table::TABLE {
        assert!(seen.insert(*en), "twice: {en}");
        assert!(texts.iter().all(|text| !text.trim().is_empty()), "{en}");
        assert_eq!(t_for(Lang::En, en), *en);
        assert_eq!(t_for(Lang::Fr, en), texts[0]);
    }
    assert_eq!(t_for(Lang::Eo, "not in the table"), "not in the table");
}

/// Pick the localized string for the active language.
pub(crate) fn tr(en: &'static str, fr: &'static str, es: &'static str, eo: &'static str) -> &'static str {
    tr_for(current(), en, fr, es, eo)
}

fn tr_for(lang: Lang, en: &'static str, fr: &'static str, es: &'static str, eo: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Es => es,
        Lang::Eo => eo,
    }
}

/// Modal window titles.
pub(crate) fn modal_title(key: &str) -> &'static str {
    modal_title_for(current(), key)
}

fn modal_title_for(lang: Lang, key: &str) -> &'static str {
    match key {
        "machine_tools" => tr_for(lang, "Machine tools", "Outils de machine", "Herramientas de máquina", "Maŝiniloj"),
        "media_library" => {
            tr_for(lang, "Media library", "Bibliothèque de médias", "Biblioteca de medios", "Medibiblioteko")
        }
        "download_iso" => tr_for(lang, "Download ISO", "Télécharger une ISO", "Descargar ISO", "Elŝuti ISO"),
        "preferences" => tr_for(lang, "Preferences", "Préférences", "Preferencias", "Agordoj"),
        "support_bundle" => {
            tr_for(lang, "Support bundle", "Dossier de diagnostic", "Paquete de soporte", "Subtena pakaĵo")
        }
        "keyboard_shortcuts" => {
            tr_for(lang, "Keyboard shortcuts", "Raccourcis clavier", "Atajos de teclado", "Klavar-kombinoj")
        }
        "third_party" => {
            tr_for(lang, "Third-party software", "Logiciels tiers", "Software de terceros", "Triaparta programaro")
        }
        "about_nightly" => tr_for(
            lang,
            "About Cubeo Nightly",
            "À propos de Cubeo Nightly",
            "Acerca de Cubeo Nightly",
            "Pri Cubeo Nightly",
        ),
        "about" => tr_for(lang, "About Cubeo", "À propos de Cubeo", "Acerca de Cubeo", "Pri Cubeo"),
        "add_existing" => tr_for(
            lang,
            "Add existing machine",
            "Ajouter une machine existante",
            "Añadir máquina existente",
            "Aldoni ekzistantan maŝinon",
        ),
        "import_appliance" => {
            tr_for(lang, "Import appliance", "Importer une appliance", "Importar dispositivo", "Importi aparaton")
        }
        "new_vm" => tr_for(
            lang,
            "New virtual machine",
            "Nouvelle machine virtuelle",
            "Nueva máquina virtual",
            "Nova virtuala maŝino",
        ),
        "machine_settings" => tr_for(
            lang,
            "Machine settings",
            "Configuration de la machine",
            "Configuración de la máquina",
            "Maŝinaj agordoj",
        ),
        _ => "Cubeo",
    }
}

/// Wizard step labels for New virtual machine.
pub(crate) fn wizard_step(index: usize) -> &'static str {
    wizard_step_for(current(), index)
}

fn wizard_step_for(lang: Lang, index: usize) -> &'static str {
    match index {
        0 => tr_for(lang, "1. Name & OS", "1. Nom et OS", "1. Nombre y SO", "1. Nomo kaj OS"),
        1 => tr_for(lang, "2. Hardware", "2. Matériel", "2. Hardware", "2. Aparataro"),
        2 => tr_for(
            lang,
            "3. Storage & Network",
            "3. Stockage et réseau",
            "3. Almacenamiento y red",
            "3. Konservejo kaj reto",
        ),
        _ => tr_for(lang, "4. Summary", "4. Résumé", "4. Resumen", "4. Resumo"),
    }
}

/// Settings category labels.
pub(crate) fn settings_category(id: &str) -> &'static str {
    settings_category_for(current(), id)
}

fn settings_category_for(lang: Lang, id: &str) -> &'static str {
    match id {
        "general" => tr_for(lang, "General", "Général", "General", "Ĝenerala"),
        "system" => tr_for(lang, "System", "Système", "Sistema", "Sistemo"),
        "display" => tr_for(lang, "Display", "Affichage", "Pantalla", "Ekrano"),
        "storage" => tr_for(lang, "Storage", "Stockage", "Almacenamiento", "Konservejo"),
        "sound" => tr_for(lang, "Sound", "Audio", "Sonido", "Sono"),
        "network" => tr_for(lang, "Network", "Réseau", "Red", "Reto"),
        "ports" => tr_for(lang, "Serial port", "Port série", "Puerto serie", "Seria pordo"),
        "devices" => tr_for(lang, "Devices", "Périphériques", "Dispositivos", "Aparatoj"),
        "shares" => {
            tr_for(lang, "Shared folders", "Dossiers partagés", "Carpetas compartidas", "Komunigitaj dosierujoj")
        }
        "security" => tr_for(lang, "Security", "Sécurité", "Seguridad", "Sekureco"),
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_detection_handles_supported_prefixes() {
        assert_eq!(Lang::from_locale("fr_FR.UTF-8"), Lang::Fr);
        assert_eq!(Lang::from_locale("es-ES"), Lang::Es);
        assert_eq!(Lang::from_locale("eo"), Lang::Eo);
        assert_eq!(Lang::from_locale("de_DE.UTF-8"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
    }

    #[test]
    fn every_language_returns_non_empty_labels() {
        let keys = [
            "machine_tools",
            "media_library",
            "download_iso",
            "preferences",
            "support_bundle",
            "keyboard_shortcuts",
            "third_party",
            "about_nightly",
            "about",
            "add_existing",
            "import_appliance",
            "new_vm",
            "machine_settings",
        ];
        let cats =
            ["general", "system", "display", "storage", "sound", "network", "ports", "devices", "shares", "security"];
        for lang in Lang::ALL {
            assert!(!lang.code().is_empty() && !lang.label().is_empty());
            for k in keys {
                assert!(!modal_title_for(lang, k).is_empty(), "{lang:?} missing {k}");
            }
            for i in 0..4 {
                assert!(!wizard_step_for(lang, i).is_empty(), "{lang:?} missing step {i}");
            }
            for c in cats {
                assert!(!settings_category_for(lang, c).is_empty(), "{lang:?} missing cat {c}");
            }
        }
        assert_eq!(tr_for(Lang::Fr, "Back", "Retour", "Atrás", "Reen"), "Retour");
        assert_eq!(tr_for(Lang::Es, "Next", "Suivant", "Siguiente", "Sekva"), "Siguiente");
        assert_eq!(tr_for(Lang::Eo, "Summary", "Résumé", "Resumen", "Resumo"), "Resumo");
    }
}
