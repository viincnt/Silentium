//! Español.

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        Msg::Settings => "Ajustes",
        Msg::Docs => "Documentación",
        Msg::Update => "Actualizar",
        Msg::ProfileSettings => "Ajustes de perfiles",
        Msg::Appearance => "Apariencia",
        Msg::Profiles => "Perfiles",
        Msg::About => "Acerca de",
        Msg::AppearanceBlurb => "Tema, colores, fuente y la propia ventana.",
        Msg::ProfilesBlurb => {
            "Cómo una pestaña nueva inicia su shell. El perfil integrado ejecuta el shell de tu sistema."
        }
        Msg::AboutBlurb => "Qué es esto y en qué se ejecuta.",
        Msg::Theme => "Tema",
        Msg::ModeSystem => "Sistema",
        Msg::ModeLight => "Claro",
        Msg::ModeDark => "Oscuro",
        Msg::ColorMode => "Modo",
        Msg::DarkTheme => "Tema oscuro",
        Msg::LightTheme => "Tema claro",
        Msg::Modified => "modificado",
        Msg::CustomizeColors => "Personalizar colores",
        Msg::CustomizeColorsBlurb => {
            "Edita los colores del tema en uso, o guárdalos como tu propio tema."
        }
        Msg::ModeBlurb => "Claro, oscuro, o seguir al sistema.",
        Msg::DarkThemeBlurb => "Se usa cuando la ventana es oscura.",
        Msg::LightThemeBlurb => "Se usa cuando la ventana es clara.",
        Msg::FontBlurb => "Las fuentes monoespaciadas son las que mejor van en un terminal.",
        Msg::PaddingBlurb => "Espacio entre el borde de la ventana y el terminal.",
        Msg::Text => "Texto",
        Msg::ColorsBlurb => {
            "Edita los colores del tema en uso. Escribe un valor hexadecimal, como #1e2024."
        }
        Msg::Background => "Fondo",
        Msg::Foreground => "Texto",
        Msg::Cursor => "Cursor",
        Msg::Selection => "Selección",
        Msg::AnsiColors => "Paleta del terminal",
        Msg::SaveTheme => "Guardar como tema",
        Msg::ThemeNameHint => "Mi tema",
        Msg::Search => "Buscar…",
        Msg::Monospace => "Monoespaciada",
        Msg::OtherFonts => "Otras fuentes",
        Msg::Save => "Guardar",
        Msg::Discard => "Descartar cambios",
        Msg::Delete => "Eliminar tema",
        Msg::NameTaken => "Ese nombre pertenece a un tema que viene con la app.",
        Msg::NameEmpty => "Ponle un nombre al tema.",
        Msg::SaveFailed => "No se pudo escribir el tema.",
        Msg::Saved => "Guardado. Ya está en las listas de temas.",
        Msg::Font => "Fuente",
        Msg::Size => "Tamaño",
        Msg::LineHeight => "Altura de línea",
        Msg::Window => "Ventana",
        Msg::Opacity => "Opacidad",
        Msg::OpacityNote => {
            "Por debajo del 100 %, el terminal deja ver lo que hay detrás de la ventana."
        }
        Msg::Blur => "Desenfoque",
        Msg::BlurNote => "Desenfoca lo que se ve a través, donde el sistema lo permite.",
        Msg::Padding => "Margen interior",
        Msg::Language => "Idioma",
        Msg::LanguageNote => "Vendrán más idiomas.",
        Msg::RestoreDefaults => "Restaurar valores predeterminados",
        Msg::RestoreDefaultsBlurb => {
            "El tema, los colores, la fuente, la ventana y el idioma vuelven a como venían."
        }
        Msg::Restore => "Restaurar",
        Msg::Reset => "Restablecer",
        Msg::BuiltIn => "Integrado",
        Msg::Custom => "Personalizado",
        Msg::ProfileIcon => "Icono",
        Msg::ProfileColor => "Color",
        Msg::IconsGeneral => "General",
        Msg::IconsSystems => "Shells y sistemas",
        Msg::IconsLanguages => "Lenguajes",
        Msg::IconsTools => "Herramientas y nube",
        Msg::ColorAuto => "Auto",
        Msg::ColorMono => "Texto",
        Msg::ColorAutoNote => "Auto da a un logotipo el color de su marca.",
        Msg::NoCustomProfiles => "Aún no hay perfiles personalizados",
        Msg::EnvVars => "Variables de entorno",
        Msg::AddVariable => "Añadir variable",
        Msg::EnvNameHint => "NOMBRE",
        Msg::EnvValueHint => "valor",
        Msg::SetDefault => "Establecer como predeterminado",
        Msg::SetDefaultBlurb => "Usar este perfil al crear pestañas nuevas.",
        Msg::NewProfile => "Perfil nuevo",
        Msg::NewProfileName => "Perfil",
        Msg::DefaultBadge => "predeterminado",
        Msg::Duplicate => "Duplicar",
        Msg::DeleteProfile => "Eliminar perfil",
        Msg::ProfileName => "Nombre",
        Msg::ProfileNameHint => "Nombre del perfil",
        Msg::Shell => "Shell",
        Msg::ShellHint => "$SHELL",
        Msg::Arguments => "Argumentos",
        Msg::ArgumentsHint => "Sin argumentos",
        Msg::StartsIn => "Inicia en",
        Msg::StartsInHint => "Donde se abrió la app",
        Msg::ProfilesNote => {
            if cfg!(target_os = "macos") {
                "El perfil predeterminado se abre con Cmd+T; los demás están en el menú del divisor junto a +."
            } else {
                "El perfil predeterminado se abre con Ctrl+Mayús+T; los demás están en el menú del divisor junto a +."
            }
        }
        Msg::Terminal => "Terminal",
        Msg::Scrollback => "Historial",
        Msg::ScrollbackBlurb => {
            "Líneas guardadas para volver atrás, en cada pestaña. Menos líneas usan menos memoria."
        }
        Msg::ScrollbackOff => "Desactivado",
        Msg::ScrollbackLines => "líneas",
        Msg::Shortcuts => "Atajos",
        Msg::ShortcutsBlurb => "Las teclas que manejan la app. Haz clic en una para cambiarla.",
        Msg::ShortcutsNote => {
            if cfg!(target_os = "macos") {
                "Pulsa las teclas nuevas, o Esc para cancelar. Un atajo necesita ⌘, ⌃ o ⌥."
            } else {
                "Pulsa las teclas nuevas, o Esc para cancelar. Un atajo necesita Ctrl o Alt."
            }
        }
        Msg::PressKeys => "Pulsa las teclas…",
        Msg::NoShortcut => "Ninguno",
        Msg::ShortcutTaken => "Otro atajo ya usa esas teclas.",
        Msg::ShortcutNeedsModifier => {
            if cfg!(target_os = "macos") {
                "Usa ⌘, ⌃ o ⌥ con la tecla."
            } else {
                "Usa Ctrl o Alt con la tecla."
            }
        }
        Msg::ResetShortcut => "Restablecer",
        Msg::GroupTabs => "Pestañas",
        Msg::GroupTerminal => "Terminal",
        Msg::GroupApp => "App",
        Msg::GroupSystem => "Sistema",
        Msg::Or => "o",
        Msg::ResetAllShortcuts => "Restablecer todo",
        Msg::KeyNewTab => "Pestaña nueva",
        Msg::KeyCloseTab => "Cerrar pestaña",
        Msg::KeyNextTab => "Pestaña siguiente",
        Msg::KeyPrevTab => "Pestaña anterior",
        Msg::KeyOpenSettings => "Abrir ajustes",
        Msg::KeyOpenAbout => "Acerca de Silentium",
        Msg::KeyOpenDocs => "Abrir la documentación",
        Msg::KeyNormalMode => "Modo normal (teclas de vi y Vimium)",
        Msg::KeyDebugHud => "Mostrar el contador de fotogramas",
        Msg::ShortcutsTabApp => "App",
        Msg::ShortcutsTabNormal => "Modo normal",
        Msg::NormalKeysNote => {
            "Teclas del modo normal, que tiene su propio atajo para activarlo en App. Haz clic en una, escribe las teclas (una o dos, como gg) y espera un momento. Dentro del modo normal, F1 las lista."
        }
        Msg::NormalKeyTaken => "Otro comando ya usa esas teclas, o empieza con ellas.",
        Msg::NormalKeyDigit => {
            "Los números son para repeticiones (5j), así que una tecla no puede empezar por uno."
        }
        Msg::NormalKeyTooLong => "Una secuencia puede tener tres teclas como máximo.",
        Msg::PressKeysThenWait => "Escribe las teclas y espera…",
        Msg::KeyQuit => "Salir de Silentium",
        Msg::KeyHide => "Ocultar Silentium",
        Msg::KeyHideOthers => "Ocultar otras apps",
        Msg::Updates => "Actualizaciones",
        Msg::CheckForUpdates => "Buscar actualizaciones",
        Msg::CheckAutomatically => "Buscar automáticamente",
        Msg::CheckAutomaticallyBlurb => {
            "Pide a GitHub la última versión al abrir la app, y cada pocas horas después. Solo se envía la versión."
        }
        Msg::UpdateChecking => "Buscando actualizaciones…",
        Msg::UpdateUpToDate => "Tienes la última versión.",
        Msg::UpdateAvailable => "está disponible",
        Msg::UpdateInstall => "Descargar e instalar",
        Msg::UpdateDownloading => "Descargando",
        Msg::UpdateInstalling => "Instalando, la app se reinicia al terminar…",
        Msg::UpdateFailed => "La actualización no funcionó",
        Msg::UpdateNotes => "Novedades",
        Msg::UpdateLater => "Más tarde",
        Msg::UpdateNotifyTitle => "Actualización disponible",
        Msg::Tagline => "Un emulador de terminal escrito en Rust",
        Msg::Version => "Versión",
        Msg::SystemInformation => "Información del sistema",
        Msg::OperatingSystem => "Sistema operativo",
        Msg::Architecture => "Arquitectura",
        Msg::Links => "Enlaces",
        Msg::Credits => "Créditos",
        Msg::CreditsBlurb => {
            "Los temas clásicos usan los colores que publicaron sus autores, todos bajo licencia MIT."
        }
        Msg::ColorsBy => "Colores de",
        Msg::Flavor => "Variante",
        Msg::DocsDetail => "Lee cómo funciona Silentium",
        Msg::Changelog => "Registro de cambios",
        Msg::ChangelogDetail => "Mira las novedades de esta versión",
        Msg::Open => "Abrir",
        Msg::Copyright => "© 2026 Silentium. Código abierto bajo MIT o Apache-2.0.",
    }
}
