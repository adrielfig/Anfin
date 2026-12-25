//! Every text the user sees. To add a language, write its block and list it in `LANGUAGES`.

use windows::Win32::Globalization::GetUserDefaultUILanguage;

pub static LANGUAGES: [&Language; 8] =
    [&ENGLISH, &GERMAN, &SPANISH, &FRENCH, &PORTUGUESE, &CHINESE, &JAPANESE, &KOREAN];

/// In the texts, `{}` stands for an app, a song, a number or an error.
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    /// The primary language id of Windows, which is the same for every country.
    windows_id: u16,

    pub playing: &'static str,
    pub paused_by_user: &'static str,
    pub paused_for: &'static str,
    pub paused_for_microphone: &'static str,
    pub paused_for_full_screen: &'static str,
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
    pub microphone: &'static str,
    pub pause_for_microphone: &'static str,
    pub ignored_microphones: &'static str,
    pub microphone_hint: &'static str,
    pub pause_for_full_screen: &'static str,
    pub resume_after: &'static str,
    pub seconds: &'static str,
    pub volume: &'static str,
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

/// The language with this code. For any other code, the language of Windows, or else English.
pub fn language(code: &str) -> &'static Language {
    let windows_id = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
    let by_code = LANGUAGES.into_iter().find(|l| l.code == code);
    let by_windows = || LANGUAGES.into_iter().find(|l| l.windows_id == windows_id);
    by_code.or_else(by_windows).unwrap_or(&ENGLISH)
}

/// Puts a value where the text has `{}`.
pub fn with(text: &str, value: impl std::fmt::Display) -> String {
    text.replacen("{}", &value.to_string(), 1)
}

static ENGLISH: Language = Language {
    code: "en",
    name: "English",
    windows_id: 0x09,

    playing: "Playing: {}",
    paused_by_user: "Paused by you",
    paused_for: "Paused for {}",
    paused_for_microphone: "Paused: {} is using the microphone",
    paused_for_full_screen: "Paused: {} is in full screen",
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
    microphone: "Microphone",
    pause_for_microphone: "Pause while an app uses the microphone",
    ignored_microphones: "Ignore the microphone of:",
    microphone_hint: "Apps appear here while they use the microphone",
    pause_for_full_screen: "Pause in full screen",
    resume_after: "Resume after silence of",
    seconds: "{} seconds",
    volume: "Volume",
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

static GERMAN: Language = Language {
    code: "de",
    name: "Deutsch",
    windows_id: 0x07,

    playing: "Wiedergabe: {}",
    paused_by_user: "Von dir pausiert",
    paused_for: "Pausiert wegen {}",
    paused_for_microphone: "Pausiert: {} verwendet das Mikrofon",
    paused_for_full_screen: "Pausiert: {} läuft im Vollbild",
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
    microphone: "Mikrofon",
    pause_for_microphone: "Pausieren, während eine App das Mikrofon verwendet",
    ignored_microphones: "Mikrofon ignorieren bei:",
    microphone_hint: "Apps erscheinen hier, während sie das Mikrofon verwenden",
    pause_for_full_screen: "Bei Vollbild pausieren",
    resume_after: "Fortsetzen nach Stille von",
    seconds: "{} Sekunden",
    volume: "Lautstärke",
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

static SPANISH: Language = Language {
    code: "es",
    name: "Español",
    windows_id: 0x0a,

    playing: "Reproduciendo: {}",
    paused_by_user: "En pausa por ti",
    paused_for: "En pausa por {}",
    paused_for_microphone: "En pausa: {} está usando el micrófono",
    paused_for_full_screen: "En pausa: {} está en pantalla completa",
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
    microphone: "Micrófono",
    pause_for_microphone: "Pausar mientras una aplicación usa el micrófono",
    ignored_microphones: "Ignorar el micrófono de:",
    microphone_hint: "Las aplicaciones aparecen aquí mientras usan el micrófono",
    pause_for_full_screen: "Pausar en pantalla completa",
    resume_after: "Volver tras un silencio de",
    seconds: "{} segundos",
    volume: "Volumen",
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

static FRENCH: Language = Language {
    code: "fr",
    name: "Français",
    windows_id: 0x0c,

    playing: "Lecture : {}",
    paused_by_user: "En pause (par vous)",
    paused_for: "En pause à cause de {}",
    paused_for_microphone: "En pause : {} utilise le micro",
    paused_for_full_screen: "En pause : {} est en plein écran",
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
    microphone: "Micro",
    pause_for_microphone: "Mettre en pause quand une application utilise le micro",
    ignored_microphones: "Ignorer le micro de :",
    microphone_hint: "Les applications apparaissent ici quand elles utilisent le micro",
    pause_for_full_screen: "Mettre en pause en plein écran",
    resume_after: "Reprendre après un silence de",
    seconds: "{} secondes",
    volume: "Volume",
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

static PORTUGUESE: Language = Language {
    code: "pt-BR",
    name: "Português (Brasil)",
    windows_id: 0x16,

    playing: "Tocando: {}",
    paused_by_user: "Pausado por você",
    paused_for: "Em pausa por causa de {}",
    paused_for_microphone: "Em pausa: {} está usando o microfone",
    paused_for_full_screen: "Em pausa: {} está em tela cheia",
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
    microphone: "Microfone",
    pause_for_microphone: "Pausar enquanto um aplicativo usa o microfone",
    ignored_microphones: "Ignorar o microfone de:",
    microphone_hint: "Os aplicativos aparecem aqui enquanto usam o microfone",
    pause_for_full_screen: "Pausar em tela cheia",
    resume_after: "Voltar após silêncio de",
    seconds: "{} segundos",
    volume: "Volume",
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

static CHINESE: Language = Language {
    code: "zh-CN",
    name: "简体中文",
    windows_id: 0x04,

    playing: "正在播放：{}",
    paused_by_user: "已由你暂停",
    paused_for: "因 {} 而暂停",
    paused_for_microphone: "已暂停：{} 正在使用麦克风",
    paused_for_full_screen: "已暂停：{} 正在全屏显示",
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
    microphone: "麦克风",
    pause_for_microphone: "应用使用麦克风时暂停",
    ignored_microphones: "忽略以下应用的麦克风：",
    microphone_hint: "应用使用麦克风时会显示在这里",
    pause_for_full_screen: "全屏时暂停",
    resume_after: "静音多久后继续",
    seconds: "{} 秒",
    volume: "音量",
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

static JAPANESE: Language = Language {
    code: "ja",
    name: "日本語",
    windows_id: 0x11,

    playing: "再生中: {}",
    paused_by_user: "一時停止中（手動）",
    paused_for: "{} のため一時停止中",
    paused_for_microphone: "一時停止中: {} がマイクを使用しています",
    paused_for_full_screen: "一時停止中: {} が全画面表示です",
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
    microphone: "マイク",
    pause_for_microphone: "アプリがマイクを使用している間は一時停止",
    ignored_microphones: "マイクの使用を無視するアプリ:",
    microphone_hint: "マイクを使用中のアプリがここに表示されます",
    pause_for_full_screen: "全画面表示のときは一時停止",
    resume_after: "再開までの無音時間",
    seconds: "{} 秒",
    volume: "音量",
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

static KOREAN: Language = Language {
    code: "ko",
    name: "한국어",
    windows_id: 0x12,

    playing: "재생 중: {}",
    paused_by_user: "직접 일시정지함",
    paused_for: "일시정지됨 (원인: {})",
    paused_for_microphone: "일시정지됨: {} 앱이 마이크를 사용 중",
    paused_for_full_screen: "일시정지됨: {} 앱이 전체 화면",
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
    microphone: "마이크",
    pause_for_microphone: "앱이 마이크를 사용하는 동안 일시정지",
    ignored_microphones: "마이크 사용을 무시할 앱:",
    microphone_hint: "마이크를 사용하는 앱이 여기에 표시됩니다",
    pause_for_full_screen: "전체 화면일 때 일시정지",
    resume_after: "다시 재생하기까지의 무음 시간",
    seconds: "{}초",
    volume: "볼륨",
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
        for l in LANGUAGES {
            let texts = [
                l.playing,
                l.paused_for,
                l.paused_for_microphone,
                l.paused_for_full_screen,
                l.seconds,
                l.echo_found,
                l.save_failed,
                l.launch_failed,
            ];
            for text in texts {
                assert_eq!(text.matches("{}").count(), 1, "{}: {text}", l.code);
            }
        }
    }

    #[test]
    fn languages_are_found_by_code() {
        for l in LANGUAGES {
            assert_eq!(language(l.code).name, l.name);
        }
        assert_eq!(language("auto").name, language("unknown").name);
    }
}
