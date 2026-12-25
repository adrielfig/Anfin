//! Every text the user sees, in every language.
//!
//! To add a language: add it to [`Lang`] and [`Lang::ALL`], then follow the compiler.
//! In texts, `{}` stands for the app, song, number or error they are about.

use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lang {
    English,
    German,
    Spanish,
    French,
    Portuguese,
    Chinese,
    Japanese,
    Korean,
}

impl Lang {
    pub const ALL: [Lang; 8] = [
        Lang::English,
        Lang::German,
        Lang::Spanish,
        Lang::French,
        Lang::Portuguese,
        Lang::Chinese,
        Lang::Japanese,
        Lang::Korean,
    ];

    /// Name in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Lang::English => "en",
            Lang::German => "de",
            Lang::Spanish => "es",
            Lang::French => "fr",
            Lang::Portuguese => "pt-BR",
            Lang::Chinese => "zh-CN",
            Lang::Japanese => "ja",
            Lang::Korean => "ko",
        }
    }

    /// Name in the menu, in the language itself.
    pub fn name(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::German => "Deutsch",
            Lang::Spanish => "Español",
            Lang::French => "Français",
            Lang::Portuguese => "Português (Brasil)",
            Lang::Chinese => "简体中文",
            Lang::Japanese => "日本語",
            Lang::Korean => "한국어",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(code))
    }

    /// The language Windows itself is shown in, or English if there is no translation.
    pub fn of_windows() -> Lang {
        Lang::from_windows_id(unsafe { GetUserDefaultUILanguage() })
    }

    fn from_windows_id(id: u16) -> Lang {
        // The low ten bits are the language, the others the country.
        match id & 0x3ff {
            0x07 => Lang::German,
            0x0a => Lang::Spanish,
            0x0c => Lang::French,
            0x16 => Lang::Portuguese,
            0x04 => Lang::Chinese,
            0x11 => Lang::Japanese,
            0x12 => Lang::Korean,
            _ => Lang::English,
        }
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Lang::English => &ENGLISH,
            Lang::German => &GERMAN,
            Lang::Spanish => &SPANISH,
            Lang::French => &FRENCH,
            Lang::Portuguese => &PORTUGUESE,
            Lang::Chinese => &CHINESE,
            Lang::Japanese => &JAPANESE,
            Lang::Korean => &KOREAN,
        }
    }
}

pub struct Texts {
    pub playing: &'static str,
    pub paused_by_user: &'static str,
    pub paused_for: &'static str,
    pub waiting: &'static str,
    pub no_songs: &'static str,
    pub untitled: &'static str,

    pub pause: &'static str,
    pub resume: &'static str,
    pub next: &'static str,
    pub app_sounds: &'static str,
    pub app_sounds_hint: &'static str,
    pub rule_pause: &'static str,
    pub rule_ignore_short: &'static str,
    pub rule_ignore: &'static str,
    pub note_pause: &'static str,
    pub note_ignore_short: &'static str,
    pub note_ignore: &'static str,
    pub volume: &'static str,
    pub resume_after: &'static str,
    pub seconds: &'static str,
    pub shuffle: &'static str,
    pub choose_folder: &'static str,
    pub open_folder: &'static str,
    pub start_with_windows: &'static str,
    pub language: &'static str,
    pub language_auto: &'static str,
    pub exit: &'static str,
    pub folder_window: &'static str,

    pub echo_found: &'static str,
    pub already_open: &'static str,
    pub save_failed: &'static str,
    pub startup_failed: &'static str,
    pub launch_failed: &'static str,
}

/// Puts a value where the text has `{}`.
pub fn with(text: &str, value: impl std::fmt::Display) -> String {
    text.replacen("{}", &value.to_string(), 1)
}

static ENGLISH: Texts = Texts {
    playing: "Playing: {}",
    paused_by_user: "Paused by you",
    paused_for: "Paused for {}",
    waiting: "Waiting for silence",
    no_songs: "No songs to play in this folder",
    untitled: "(untitled)",

    pause: "Pause",
    resume: "Resume",
    next: "Next song",
    app_sounds: "App sounds",
    app_sounds_hint: "Open an app that plays sound to see it here",
    rule_pause: "Pause the music",
    rule_ignore_short: "Ignore notifications only (short sounds)",
    rule_ignore: "Always ignore",
    note_pause: "pauses the music",
    note_ignore_short: "notifications ignored",
    note_ignore: "ignored",
    volume: "Volume",
    resume_after: "Resume after silence of",
    seconds: "{} seconds",
    shuffle: "Shuffle",
    choose_folder: "Choose folder…",
    open_folder: "Open folder",
    start_with_windows: "Start with Windows",
    language: "Language",
    language_auto: "Automatic (same as Windows)",
    exit: "Exit",
    folder_window: "Folder with the background music",

    echo_found: "{} captures the PC's audio and was interrupting the music. It will be ignored from now on.",
    already_open: "Anfin is already running, here in the tray.",
    save_failed: "Could not save the settings: {}",
    startup_failed: "Could not change whether Anfin starts with Windows.",
    launch_failed: "Anfin could not start:\n{}",
};

static SPANISH: Texts = Texts {
    playing: "Reproduciendo: {}",
    paused_by_user: "En pausa por ti",
    paused_for: "En pausa por {}",
    waiting: "Esperando silencio",
    no_songs: "No hay canciones para reproducir en esta carpeta",
    untitled: "(sin título)",

    pause: "Pausar",
    resume: "Reanudar",
    next: "Siguiente canción",
    app_sounds: "Sonidos de aplicaciones",
    app_sounds_hint: "Abre una aplicación con sonido para verla aquí",
    rule_pause: "Pausar la música",
    rule_ignore_short: "Ignorar solo notificaciones (sonidos cortos)",
    rule_ignore: "Ignorar siempre",
    note_pause: "pausa la música",
    note_ignore_short: "notificaciones ignoradas",
    note_ignore: "ignorada",
    volume: "Volumen",
    resume_after: "Volver tras un silencio de",
    seconds: "{} segundos",
    shuffle: "Orden aleatorio",
    choose_folder: "Elegir carpeta…",
    open_folder: "Abrir carpeta",
    start_with_windows: "Iniciar con Windows",
    language: "Idioma",
    language_auto: "Automático (igual que Windows)",
    exit: "Salir",
    folder_window: "Carpeta con la música de fondo",

    echo_found: "{} captura el audio del PC y estaba interrumpiendo la música. A partir de ahora se ignorará.",
    already_open: "Anfin ya está abierto, aquí en la bandeja.",
    save_failed: "No se pudo guardar la configuración: {}",
    startup_failed: "No se pudo cambiar el inicio con Windows.",
    launch_failed: "Anfin no pudo iniciarse:\n{}",
};

static PORTUGUESE: Texts = Texts {
    playing: "Tocando: {}",
    paused_by_user: "Pausado por você",
    paused_for: "Em pausa por causa de {}",
    waiting: "Aguardando silêncio",
    no_songs: "Nenhuma música para tocar nesta pasta",
    untitled: "(sem título)",

    pause: "Pausar",
    resume: "Continuar",
    next: "Próxima música",
    app_sounds: "Sons de aplicativos",
    app_sounds_hint: "Abra um aplicativo com som para ele aparecer aqui",
    rule_pause: "Pausar a música",
    rule_ignore_short: "Ignorar só notificações (sons curtos)",
    rule_ignore: "Ignorar sempre",
    note_pause: "pausa a música",
    note_ignore_short: "notificações ignoradas",
    note_ignore: "ignorado",
    volume: "Volume",
    resume_after: "Voltar após silêncio de",
    seconds: "{} segundos",
    shuffle: "Ordem aleatória",
    choose_folder: "Escolher pasta…",
    open_folder: "Abrir a pasta",
    start_with_windows: "Iniciar com o Windows",
    language: "Idioma",
    language_auto: "Automático (igual ao Windows)",
    exit: "Sair",
    folder_window: "Pasta com as músicas de fundo",

    echo_found: "{} capta o áudio do PC e estava interrompendo a música. A partir de agora será ignorado.",
    already_open: "O Anfin já está aberto, aqui na bandeja.",
    save_failed: "Não foi possível salvar as configurações: {}",
    startup_failed: "Não foi possível mudar a inicialização com o Windows.",
    launch_failed: "O Anfin não conseguiu iniciar:\n{}",
};

static GERMAN: Texts = Texts {
    playing: "Wiedergabe: {}",
    paused_by_user: "Von dir pausiert",
    paused_for: "Pausiert wegen {}",
    waiting: "Warten auf Stille",
    no_songs: "Keine Titel zum Abspielen in diesem Ordner",
    untitled: "(ohne Titel)",

    pause: "Pause",
    resume: "Fortsetzen",
    next: "Nächster Titel",
    app_sounds: "App-Sounds",
    app_sounds_hint: "Öffne eine App mit Ton, damit sie hier erscheint",
    rule_pause: "Musik pausieren",
    rule_ignore_short: "Nur Benachrichtigungen ignorieren (kurze Töne)",
    rule_ignore: "Immer ignorieren",
    note_pause: "pausiert die Musik",
    note_ignore_short: "Benachrichtigungen ignoriert",
    note_ignore: "ignoriert",
    volume: "Lautstärke",
    resume_after: "Fortsetzen nach Stille von",
    seconds: "{} Sekunden",
    shuffle: "Zufallswiedergabe",
    choose_folder: "Ordner auswählen…",
    open_folder: "Ordner öffnen",
    start_with_windows: "Mit Windows starten",
    language: "Sprache",
    language_auto: "Automatisch (wie Windows)",
    exit: "Beenden",
    folder_window: "Ordner mit der Hintergrundmusik",

    echo_found: "{} nimmt den Ton des PCs auf und hat die Musik unterbrochen. Die App wird ab jetzt ignoriert.",
    already_open: "Anfin läuft bereits, hier im Infobereich.",
    save_failed: "Die Einstellungen konnten nicht gespeichert werden: {}",
    startup_failed: "Der Start mit Windows konnte nicht geändert werden.",
    launch_failed: "Anfin konnte nicht gestartet werden:\n{}",
};

static FRENCH: Texts = Texts {
    playing: "Lecture : {}",
    paused_by_user: "En pause (par vous)",
    paused_for: "En pause à cause de {}",
    waiting: "En attente de silence",
    no_songs: "Aucun morceau à lire dans ce dossier",
    untitled: "(sans titre)",

    pause: "Pause",
    resume: "Reprendre",
    next: "Morceau suivant",
    app_sounds: "Sons des applications",
    app_sounds_hint: "Ouvrez une application qui émet du son pour la voir ici",
    rule_pause: "Mettre la musique en pause",
    rule_ignore_short: "Ignorer seulement les notifications (sons courts)",
    rule_ignore: "Toujours ignorer",
    note_pause: "met la musique en pause",
    note_ignore_short: "notifications ignorées",
    note_ignore: "ignorée",
    volume: "Volume",
    resume_after: "Reprendre après un silence de",
    seconds: "{} secondes",
    shuffle: "Lecture aléatoire",
    choose_folder: "Choisir le dossier…",
    open_folder: "Ouvrir le dossier",
    start_with_windows: "Démarrer avec Windows",
    language: "Langue",
    language_auto: "Automatique (comme Windows)",
    exit: "Quitter",
    folder_window: "Dossier de la musique de fond",

    echo_found: "{} capture le son du PC et interrompait la musique. L'application sera désormais ignorée.",
    already_open: "Anfin est déjà ouvert, ici dans la zone de notification.",
    save_failed: "Impossible d'enregistrer les paramètres : {}",
    startup_failed: "Impossible de modifier le démarrage avec Windows.",
    launch_failed: "Anfin n'a pas pu démarrer :\n{}",
};

static CHINESE: Texts = Texts {
    playing: "正在播放：{}",
    paused_by_user: "已由你暂停",
    paused_for: "因 {} 而暂停",
    waiting: "正在等待安静",
    no_songs: "此文件夹中没有可播放的歌曲",
    untitled: "（无标题）",

    pause: "暂停",
    resume: "继续",
    next: "下一首",
    app_sounds: "应用声音",
    app_sounds_hint: "打开会发声的应用，它就会显示在这里",
    rule_pause: "暂停音乐",
    rule_ignore_short: "仅忽略通知（短促声音）",
    rule_ignore: "始终忽略",
    note_pause: "暂停音乐",
    note_ignore_short: "已忽略通知",
    note_ignore: "已忽略",
    volume: "音量",
    resume_after: "静音多久后继续",
    seconds: "{} 秒",
    shuffle: "随机播放",
    choose_folder: "选择文件夹…",
    open_folder: "打开文件夹",
    start_with_windows: "随 Windows 启动",
    language: "语言",
    language_auto: "自动（与 Windows 相同）",
    exit: "退出",
    folder_window: "背景音乐文件夹",

    echo_found: "{} 会捕获电脑的声音，一直在打断音乐。从现在起将忽略它。",
    already_open: "Anfin 已在运行，就在托盘这里。",
    save_failed: "无法保存设置：{}",
    startup_failed: "无法更改随 Windows 启动的设置。",
    launch_failed: "Anfin 无法启动：\n{}",
};

static JAPANESE: Texts = Texts {
    playing: "再生中: {}",
    paused_by_user: "一時停止中（手動）",
    paused_for: "{} のため一時停止中",
    waiting: "静かになるのを待っています",
    no_songs: "このフォルダーに再生できる曲がありません",
    untitled: "（タイトルなし）",

    pause: "一時停止",
    resume: "再開",
    next: "次の曲",
    app_sounds: "アプリの音",
    app_sounds_hint: "音の出るアプリを開くと、ここに表示されます",
    rule_pause: "音楽を一時停止する",
    rule_ignore_short: "通知だけを無視する（短い音）",
    rule_ignore: "常に無視する",
    note_pause: "音楽を一時停止",
    note_ignore_short: "通知を無視",
    note_ignore: "無視",
    volume: "音量",
    resume_after: "再開までの無音時間",
    seconds: "{} 秒",
    shuffle: "シャッフル",
    choose_folder: "フォルダーを選択…",
    open_folder: "フォルダーを開く",
    start_with_windows: "Windows の起動時に開始",
    language: "言語",
    language_auto: "自動（Windows と同じ）",
    exit: "終了",
    folder_window: "BGM のフォルダー",

    echo_found: "{} が PC の音声を取り込んでいて、音楽が中断されていました。今後は無視します。",
    already_open: "Anfin はすでに起動しています（通知領域のここです）。",
    save_failed: "設定を保存できませんでした: {}",
    startup_failed: "Windows の起動時に開始する設定を変更できませんでした。",
    launch_failed: "Anfin を起動できませんでした:\n{}",
};

static KOREAN: Texts = Texts {
    playing: "재생 중: {}",
    paused_by_user: "직접 일시정지함",
    paused_for: "일시정지됨 (원인: {})",
    waiting: "조용해지기를 기다리는 중",
    no_songs: "이 폴더에 재생할 노래가 없습니다",
    untitled: "(제목 없음)",

    pause: "일시정지",
    resume: "계속 재생",
    next: "다음 곡",
    app_sounds: "앱 소리",
    app_sounds_hint: "소리를 내는 앱을 열면 여기에 표시됩니다",
    rule_pause: "음악 일시정지",
    rule_ignore_short: "알림만 무시 (짧은 소리)",
    rule_ignore: "항상 무시",
    note_pause: "음악을 일시정지함",
    note_ignore_short: "알림 무시됨",
    note_ignore: "무시됨",
    volume: "볼륨",
    resume_after: "다시 재생하기까지의 무음 시간",
    seconds: "{}초",
    shuffle: "셔플",
    choose_folder: "폴더 선택…",
    open_folder: "폴더 열기",
    start_with_windows: "Windows 시작 시 실행",
    language: "언어",
    language_auto: "자동 (Windows와 동일)",
    exit: "종료",
    folder_window: "배경 음악 폴더",

    echo_found: "PC 소리를 캡처하는 앱이 음악을 중단시키고 있었습니다: {}. 이제부터 무시합니다.",
    already_open: "Anfin이 이미 실행 중입니다. 여기 트레이에 있습니다.",
    save_failed: "설정을 저장할 수 없습니다: {}",
    startup_failed: "Windows 시작 시 실행 설정을 변경할 수 없습니다.",
    launch_failed: "Anfin을 시작할 수 없습니다:\n{}",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_have_a_place_in_every_language() {
        for lang in Lang::ALL {
            let t = lang.texts();
            for text in [t.playing, t.paused_for, t.seconds, t.echo_found, t.save_failed, t.launch_failed] {
                assert_eq!(text.matches("{}").count(), 1, "{}: {text}", lang.code());
            }
        }
    }

    #[test]
    fn codes_and_windows_ids_are_understood() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(&lang.code().to_uppercase()), Some(lang));
        }
        assert_eq!(Lang::from_code("xx"), None);
        assert_eq!(Lang::from_windows_id(0x0416), Lang::Portuguese); // Brazil
        assert_eq!(Lang::from_windows_id(0x0816), Lang::Portuguese); // Portugal
        assert_eq!(Lang::from_windows_id(0x080a), Lang::Spanish); // Mexico
        assert_eq!(Lang::from_windows_id(0x0409), Lang::English);
        assert_eq!(Lang::from_windows_id(0x0c07), Lang::German); // Austria
        assert_eq!(Lang::from_windows_id(0x0c0c), Lang::French); // Canada
        assert_eq!(Lang::from_windows_id(0x0804), Lang::Chinese);
        assert_eq!(Lang::from_windows_id(0x0411), Lang::Japanese);
        assert_eq!(Lang::from_windows_id(0x0412), Lang::Korean);
        assert_eq!(Lang::from_windows_id(0x0410), Lang::English); // Italian: not translated
    }
}
