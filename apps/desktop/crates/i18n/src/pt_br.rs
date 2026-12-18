//! Português (Brasil).

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        Msg::Settings => "Ajustes",
        Msg::Docs => "Documentação",
        Msg::Update => "Atualizar",
        Msg::ProfileSettings => "Ajustes de perfis",
        Msg::Appearance => "Aparência",
        Msg::Profiles => "Perfis",
        Msg::About => "Sobre",
        Msg::AppearanceBlurb => "Tema, cores, fonte e a própria janela.",
        Msg::ProfilesBlurb => {
            "Como uma nova aba inicia o shell. O perfil integrado roda o shell do seu sistema."
        }
        Msg::AboutBlurb => "O que é isto e no que roda.",
        Msg::Theme => "Tema",
        Msg::ModeSystem => "Sistema",
        Msg::ModeLight => "Claro",
        Msg::ModeDark => "Escuro",
        Msg::ColorMode => "Modo",
        Msg::DarkTheme => "Tema escuro",
        Msg::LightTheme => "Tema claro",
        Msg::Modified => "modificado",
        Msg::CustomizeColors => "Personalizar cores",
        Msg::CustomizeColorsBlurb => {
            "Edite as cores do tema em uso, ou salve-as como seu próprio tema."
        }
        Msg::ModeBlurb => "Claro, escuro, ou seguir o sistema.",
        Msg::DarkThemeBlurb => "Usado quando a janela é escura.",
        Msg::LightThemeBlurb => "Usado quando a janela é clara.",
        Msg::FontBlurb => "Fontes monoespaçadas combinam melhor com um terminal.",
        Msg::PaddingBlurb => "Espaço entre a borda da janela e o terminal.",
        Msg::Text => "Texto",
        Msg::ColorsBlurb => {
            "Edite as cores do tema em uso. Digite um valor hexadecimal, como #1e2024."
        }
        Msg::Background => "Fundo",
        Msg::Foreground => "Texto",
        Msg::Cursor => "Cursor",
        Msg::Selection => "Seleção",
        Msg::AnsiColors => "Paleta do terminal",
        Msg::SaveTheme => "Salvar como tema",
        Msg::ThemeNameHint => "Meu tema",
        Msg::Search => "Buscar…",
        Msg::Monospace => "Monoespaçada",
        Msg::OtherFonts => "Outras fontes",
        Msg::Save => "Salvar",
        Msg::Discard => "Descartar alterações",
        Msg::Delete => "Excluir tema",
        Msg::NameTaken => "Esse nome pertence a um tema que já vem com o app.",
        Msg::NameEmpty => "Dê um nome ao tema.",
        Msg::SaveFailed => "Não foi possível gravar o tema.",
        Msg::Saved => "Salvo. Ele já está nas listas de temas.",
        Msg::Font => "Fonte",
        Msg::Size => "Tamanho",
        Msg::LineHeight => "Altura da linha",
        Msg::Window => "Janela",
        Msg::Opacity => "Opacidade",
        Msg::OpacityNote => "Abaixo de 100%, o terminal mostra o que está atrás da janela.",
        Msg::Blur => "Desfoque",
        Msg::BlurNote => "Desfoca o que aparece por transparência, onde o sistema permitir.",
        Msg::Padding => "Margem interna",
        Msg::Language => "Idioma",
        Msg::LanguageNote => "Mais idiomas virão.",
        Msg::RestoreDefaults => "Restaurar padrões",
        Msg::RestoreDefaultsBlurb => "Tema, cores, fonte, janela e idioma voltam a como vieram.",
        Msg::Restore => "Restaurar",
        Msg::Reset => "Redefinir",
        Msg::BuiltIn => "Integrado",
        Msg::Custom => "Personalizado",
        Msg::ProfileIcon => "Ícone",
        Msg::ProfileColor => "Cor",
        Msg::IconsGeneral => "Geral",
        Msg::IconsSystems => "Shells e sistemas",
        Msg::IconsLanguages => "Linguagens",
        Msg::IconsTools => "Ferramentas e nuvem",
        Msg::ColorAuto => "Auto",
        Msg::ColorMono => "Texto",
        Msg::ColorAutoNote => "Auto dá ao logo a cor da sua marca.",
        Msg::NoCustomProfiles => "Nenhum perfil personalizado ainda",
        Msg::EnvVars => "Variáveis de ambiente",
        Msg::AddVariable => "Adicionar variável",
        Msg::EnvNameHint => "NOME",
        Msg::EnvValueHint => "valor",
        Msg::SetDefault => "Definir como padrão",
        Msg::SetDefaultBlurb => "Usar este perfil ao criar novas abas.",
        Msg::NewProfile => "Novo perfil",
        Msg::NewProfileName => "Perfil",
        Msg::DefaultBadge => "padrão",
        Msg::Duplicate => "Duplicar",
        Msg::DeleteProfile => "Excluir perfil",
        Msg::ProfileName => "Nome",
        Msg::ProfileNameHint => "Nome do perfil",
        Msg::Shell => "Shell",
        Msg::ShellHint => "$SHELL",
        Msg::Arguments => "Argumentos",
        Msg::ArgumentsHint => "Sem argumentos",
        Msg::StartsIn => "Começa em",
        Msg::StartsInHint => "Onde o app foi aberto",
        Msg::ProfilesNote => {
            if cfg!(target_os = "macos") {
                "O perfil padrão abre com Cmd+T; os outros ficam no menu da seta ao lado do +."
            } else {
                "O perfil padrão abre com Ctrl+Shift+T; os outros ficam no menu da seta ao lado do +."
            }
        }
        Msg::Terminal => "Terminal",
        Msg::Scrollback => "Histórico",
        Msg::ScrollbackBlurb => {
            "Linhas guardadas para voltar atrás, em cada aba. Menos linhas usam menos memória."
        }
        Msg::ScrollbackOff => "Desligado",
        Msg::ScrollbackLines => "linhas",
        Msg::Shortcuts => "Atalhos",
        Msg::ShortcutsBlurb => "As teclas que comandam o app. Clique em uma para mudá-la.",
        Msg::ShortcutsNote => {
            if cfg!(target_os = "macos") {
                "Pressione as novas teclas, ou Esc para cancelar. Um atalho precisa de ⌘, ⌃ ou ⌥."
            } else {
                "Pressione as novas teclas, ou Esc para cancelar. Um atalho precisa de Ctrl ou Alt."
            }
        }
        Msg::PressKeys => "Pressione as teclas…",
        Msg::NoShortcut => "Nenhum",
        Msg::ShortcutTaken => "Outro atalho já usa essas teclas.",
        Msg::ShortcutNeedsModifier => {
            if cfg!(target_os = "macos") {
                "Use ⌘, ⌃ ou ⌥ junto com a tecla."
            } else {
                "Use Ctrl ou Alt junto com a tecla."
            }
        }
        Msg::ResetShortcut => "Redefinir",
        Msg::GroupTabs => "Abas",
        Msg::GroupTerminal => "Terminal",
        Msg::GroupApp => "App",
        Msg::GroupSystem => "Sistema",
        Msg::Or => "ou",
        Msg::ResetAllShortcuts => "Redefinir tudo",
        Msg::KeyNewTab => "Nova aba",
        Msg::KeyCloseTab => "Fechar aba",
        Msg::KeyNextTab => "Próxima aba",
        Msg::KeyPrevTab => "Aba anterior",
        Msg::KeyOpenSettings => "Abrir ajustes",
        Msg::KeyOpenAbout => "Sobre o Silentium",
        Msg::KeyOpenDocs => "Abrir a documentação",
        Msg::KeyNormalMode => "Modo normal (teclas do vi e do Vimium)",
        Msg::KeyDebugHud => "Mostrar o contador de quadros",
        Msg::ShortcutsTabApp => "App",
        Msg::ShortcutsTabNormal => "Modo normal",
        Msg::NormalKeysNote => {
            "Teclas do modo normal, que tem o próprio atalho para ligar em App. Clique em uma, digite as teclas (uma ou duas, como gg) e espere um instante. Dentro do modo normal, F1 lista todas."
        }
        Msg::NormalKeyTaken => "Outro comando já usa essas teclas, ou começa com elas.",
        Msg::NormalKeyDigit => {
            "Números servem para contagens (5j), então uma tecla não pode começar com um."
        }
        Msg::NormalKeyTooLong => "Uma sequência pode ter no máximo três teclas.",
        Msg::PressKeysThenWait => "Digite as teclas e espere…",
        Msg::KeyQuit => "Sair do Silentium",
        Msg::KeyHide => "Ocultar o Silentium",
        Msg::KeyHideOthers => "Ocultar os outros apps",
        Msg::Updates => "Atualizações",
        Msg::CheckForUpdates => "Buscar atualizações",
        Msg::CheckAutomatically => "Buscar automaticamente",
        Msg::CheckAutomaticallyBlurb => {
            "Pergunta ao GitHub pela última versão quando o app abre, e a cada poucas horas depois. Só a versão é enviada."
        }
        Msg::UpdateChecking => "Buscando atualizações…",
        Msg::UpdateUpToDate => "Você está na última versão.",
        Msg::UpdateAvailable => "está disponível",
        Msg::UpdateInstall => "Baixar e instalar",
        Msg::UpdateDownloading => "Baixando",
        Msg::UpdateInstalling => "Instalando, o app reinicia quando terminar…",
        Msg::UpdateFailed => "A atualização não funcionou",
        Msg::UpdateNotes => "Novidades",
        Msg::UpdateLater => "Depois",
        Msg::UpdateNotifyTitle => "Atualização disponível",
        Msg::Tagline => "Um emulador de terminal escrito em Rust",
        Msg::Version => "Versão",
        Msg::SystemInformation => "Informações do sistema",
        Msg::OperatingSystem => "Sistema operacional",
        Msg::Architecture => "Arquitetura",
        Msg::Links => "Links",
        Msg::Credits => "Créditos",
        Msg::CreditsBlurb => {
            "Os temas clássicos usam as cores publicadas por seus autores, todas sob a licença MIT."
        }
        Msg::ColorsBy => "Cores de",
        Msg::Flavor => "Variante",
        Msg::DocsDetail => "Leia como o Silentium funciona",
        Msg::Changelog => "Histórico de mudanças",
        Msg::ChangelogDetail => "Veja as novidades desta versão",
        Msg::Open => "Abrir",
        Msg::Copyright => "© 2026 Silentium. Código aberto sob MIT ou Apache-2.0.",
    }
}
