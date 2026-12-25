//! BoxCraft's own full-colour icons for the toolbar, the menus and the machine's details.
use crate::guest_icons::Logo;
use craft_ui::primitives::IconSpec;

macro_rules! art {
    ($($name:ident => $file:literal),+ $(,)?) => {
        $(pub(crate) static $name: Logo = Logo::svg($file, include_bytes!(concat!("../../../assets/toolbar/", $file)));)+
    };
}

art!(
    NEW => "new.svg", ADD => "add.svg", SETTINGS => "settings.svg", REMOVE => "remove.svg",
    START => "start.svg", SHOW => "show.svg", EXPORT => "export.svg", DOWNLOAD => "download.svg",
    PAUSE => "pause.svg", POWER => "power.svg", RESET => "reset.svg", GENERAL => "general.svg",
    SYSTEM => "system.svg", STORAGE => "storage.svg", NETWORK => "network.svg", FOLDER => "folder.svg",
    MEDIA => "media.svg", LOG => "log.svg", SNAPSHOT => "snapshot.svg", CLONE => "clone.svg",
    HELP => "help.svg", SOUND => "sound.svg", SERIAL => "serial.svg", DEVICES => "devices.svg",
    SECURITY => "security.svg",
);

pub(crate) fn spec(logo: &'static Logo) -> IconSpec<'static> {
    IconSpec::glyph(logo)
}
