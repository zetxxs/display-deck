// SPDX-License-Identifier: GPL-3.0-or-later

use super::Language;

pub struct OnboardingCopy {
    pub title: &'static str,
    pub step_prefix: &'static str,
    pub welcome_heading: &'static str,
    pub welcome_desc: &'static str,
    pub appearance_heading: &'static str,
    pub appearance_desc: &'static str,
    pub startup_heading: &'static str,
    pub startup_desc: &'static str,
    pub ready_heading: &'static str,
    pub ready_desc: &'static str,
    pub back_btn: &'static str,
    pub next_btn: &'static str,
    pub start_tour_btn: &'static str,
    pub skip_tour_btn: &'static str,
    pub tour_prev_btn: &'static str,
    pub tour_next_btn: &'static str,
    pub tour_finish_btn: &'static str,
    pub tour_steps: [(&'static str, &'static str); 6],
}

static ONBOARDING_ES: OnboardingCopy = OnboardingCopy {
    title: "Configuración inicial de DisplayDeck",
    step_prefix: "Paso",
    welcome_heading: "Elige tu idioma",
    welcome_desc: "Selecciona el idioma de la interfaz y del menú en la bandeja del sistema.",
    appearance_heading: "Ajusta la apariencia",
    appearance_desc: "Elige el tema, color de acento y tamaño de fuente para leer con comodidad.",
    startup_heading: "Inicio con Windows",
    startup_desc: "Configura si DisplayDeck arranca al iniciar sesión, con máxima prioridad y si restaura tu audio automáticamente.",
    ready_heading: "Todo listo para empezar",
    ready_desc: "Puedes hacer un recorrido guiado que resalta cada zona de la interfaz para ver cómo funciona.",
    back_btn: "Atrás",
    next_btn: "Siguiente",
    start_tour_btn: "Iniciar tour guiado",
    skip_tour_btn: "Empezar sin tour",
    tour_prev_btn: "Anterior",
    tour_next_btn: "Siguiente",
    tour_finish_btn: "Finalizar tour",
    tour_steps: [
        (
            "1. Perfiles y estado en vivo",
            "Aquí a la izquierda ves el estado actual de tus pantallas y todos tus perfiles guardados. Haz clic en cualquiera para verlo o aplicarlo.",
        ),
        (
            "2. Barra superior de acciones",
            "Arriba a la derecha puedes crear un perfil nuevo con '+ Guardar perfil', apagar monitores o abrir Ajustes.",
        ),
        (
            "3. Acciones del perfil o layout",
            "Aquí arriba aplicas el perfil seleccionado, capturas tu distribución actual de Windows o usas los botones rápidos de pantalla.",
        ),
        (
            "4. Escenario visual 2D",
            "En este espacio se muestran todos tus monitores. Arrástralos para alinear su posición exacta en Windows o haz doble clic en uno apagado para activarlo.",
        ),
        (
            "5. Inspector de pantalla",
            "Al seleccionar un monitor aquí ajustas resolución, frecuencia (Hz), orientación, escala DPI o lo marcas como principal.",
        ),
        (
            "6. Audio y atajos globales",
            "Aquí abajo vinculas la salida de audio (y Comunicaciones si usas Sonar o VoiceMeeter) y asignas atajos de teclado globales.",
        ),
    ],
};

static ONBOARDING_EN: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Initial Setup",
    step_prefix: "Step",
    welcome_heading: "Choose your language",
    welcome_desc: "Select the language for the main interface and the system tray menu.",
    appearance_heading: "Customize appearance",
    appearance_desc: "Pick your theme, accent color, and font size for comfortable reading.",
    startup_heading: "Windows startup",
    startup_desc: "Choose whether DisplayDeck starts at logon, uses high priority, and restores your profile audio automatically.",
    ready_heading: "You are ready to go",
    ready_desc: "Take a dynamic guided tour highlighting each area of DisplayDeck, or jump straight in.",
    back_btn: "Back",
    next_btn: "Next",
    start_tour_btn: "Start guided tour",
    skip_tour_btn: "Start without tour",
    tour_prev_btn: "Previous",
    tour_next_btn: "Next",
    tour_finish_btn: "Finish tour",
    tour_steps: [
        (
            "1. Profiles and Live State",
            "On the left you can see your live display state and every saved profile. Click any entry to inspect or apply it.",
        ),
        (
            "2. Top Action Bar",
            "At the top right, save your current setup with '+ Save profile', turn off displays, or open Settings.",
        ),
        (
            "3. Profile and Layout Controls",
            "Up here you can apply the selected profile, overwrite it with your current Windows layout, or trigger quick display modes.",
        ),
        (
            "4. Interactive 2D Stage",
            "This canvas shows all connected monitors. Drag screens to match their exact Windows coordinates or double-click a disabled screen to enable it.",
        ),
        (
            "5. Display Inspector",
            "Select any monitor to tweak resolution, refresh rate (Hz), orientation, DPI scale, or set it as your primary display.",
        ),
        (
            "6. Audio and Global Hotkeys",
            "Down here, bind playback audio devices (plus Communications for Sonar or VoiceMeeter) and assign global keyboard shortcuts.",
        ),
    ],
};

static ONBOARDING_PT: OnboardingCopy = OnboardingCopy {
    title: "Configuração inicial do DisplayDeck",
    step_prefix: "Passo",
    welcome_heading: "Escolha seu idioma",
    welcome_desc: "Selecione o idioma da interface e do menu na bandeja do sistema.",
    appearance_heading: "Personalize a aparência",
    appearance_desc: "Escolha o tema, cor de destaque e tamanho da fonte.",
    startup_heading: "Inicialização do Windows",
    startup_desc: "Defina o início com o Windows, a prioridade máxima e a restauração automática de áudio.",
    ready_heading: "Tudo pronto",
    ready_desc: "Faça um tour guiado que destaca cada área da interface.",
    back_btn: "Voltar",
    next_btn: "Próximo",
    start_tour_btn: "Iniciar tour guiado",
    skip_tour_btn: "Começar sem tour",
    tour_prev_btn: "Anterior",
    tour_next_btn: "Próximo",
    tour_finish_btn: "Concluir tour",
    tour_steps: [
        (
            "1. Perfis e estado ao vivo",
            "Aqui à esquerda você vê o estado atual das telas e todos os perfis salvos.",
        ),
        (
            "2. Barra superior",
            "Acima à direita você salva um novo perfil, desliga monitores ou abre Ajustes.",
        ),
        (
            "3. Ações do perfil",
            "Aqui em cima você aplica o perfil selecionado, captura o layout atual ou usa modos rápidos.",
        ),
        (
            "4. Palco visual 2D",
            "Arraste os monitores neste palco para alinhar suas posições no Windows ou dê clique duplo em uma tela desligada.",
        ),
        (
            "5. Inspetor de tela",
            "Selecione um monitor para ajustar resolução, frequência (Hz), orientação, escala DPI ou defini-lo como principal.",
        ),
        (
            "6. Áudio e atalhos",
            "Abaixo você vincula os dispositivos de áudio (e Comunicações) e define atalhos globais.",
        ),
    ],
};

static ONBOARDING_FR: OnboardingCopy = OnboardingCopy {
    title: "Configuration initiale de DisplayDeck",
    step_prefix: "Étape",
    welcome_heading: "Choisissez votre langue",
    welcome_desc: "Sélectionnez la langue de l'interface et du menu de la zone de notification.",
    appearance_heading: "Personnalisez l'apparence",
    appearance_desc: "Choisissez le thème, la couleur d'accentuation et la taille de police.",
    startup_heading: "Démarrage Windows",
    startup_desc: "Définissez le lancement automatique, la priorité maximale et la restauration audio.",
    ready_heading: "Tout est prêt",
    ready_desc: "Suivez une visite guidée qui met en valeur chaque zone de l'interface.",
    back_btn: "Retour",
    next_btn: "Suivant",
    start_tour_btn: "Démarrer la visite",
    skip_tour_btn: "Commencer sans visite",
    tour_prev_btn: "Précédent",
    tour_next_btn: "Suivant",
    tour_finish_btn: "Terminer",
    tour_steps: [
        (
            "1. Profils et état en direct",
            "À gauche se trouvent l'état actuel de vos écrans et tous vos profils enregistrés.",
        ),
        (
            "2. Barre supérieure",
            "En haut à droite, enregistrez un profil, éteignez les écrans ou ouvrez les Paramètres.",
        ),
        (
            "3. Commandes du profil",
            "Ici en haut, appliquez le profil choisi ou capturez votre disposition Windows actuelle.",
        ),
        (
            "4. Scène visuelle 2D",
            "Faites glisser vos écrans pour aligner leur position exacte sous Windows.",
        ),
        (
            "5. Inspecteur d'écran",
            "Modifiez résolution, fréquence (Hz), orientation, échelle DPI ou l'écran principal.",
        ),
        (
            "6. Audio et raccourcis",
            "En bas, associez vos sorties audio et définissez vos raccourcis globaux.",
        ),
    ],
};

static ONBOARDING_DE: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Ersteinrichtung",
    step_prefix: "Schritt",
    welcome_heading: "Sprache wählen",
    welcome_desc: "Wählen Sie die Sprache für Oberfläche und Infobereich.",
    appearance_heading: "Darstellung anpassen",
    appearance_desc: "Wählen Sie Design, Akzentfarbe und Schriftgröße.",
    startup_heading: "Windows-Start",
    startup_desc: "Legen Sie Autostart, höchste Priorität und Audio-Wiederherstellung fest.",
    ready_heading: "Alles bereit",
    ready_desc: "Starten Sie eine geführte Tour, die jeden Bereich hervorhebt.",
    back_btn: "Zurück",
    next_btn: "Weiter",
    start_tour_btn: "Tour starten",
    skip_tour_btn: "Ohne Tour starten",
    tour_prev_btn: "Zurück",
    tour_next_btn: "Weiter",
    tour_finish_btn: "Beenden",
    tour_steps: [
        (
            "1. Profile und Live-Status",
            "Hier links sehen Sie den aktuellen Monitorstatus und Ihre gespeicherten Profile.",
        ),
        (
            "2. Obere Aktionsleiste",
            "Oben rechts speichern Sie Profile, schalten Monitore aus oder öffnen Einstellungen.",
        ),
        (
            "3. Profilaktionen",
            "Hier oben wenden Sie das gewählte Profil an oder übernehmen das aktuelle Windows-Layout.",
        ),
        (
            "4. Interaktive 2D-Bühne",
            "Ziehen Sie Monitore auf dieser Fläche, um ihre exakte Windows-Position festzulegen.",
        ),
        (
            "5. Monitor-Inspektor",
            "Passen Sie Auflösung, Bildwiederholrate (Hz), Ausrichtung und DPI-Skalierung an.",
        ),
        (
            "6. Audio und Hotkeys",
            "Unten verknüpfen Sie Audiogeräte und globale Tastenkürzel.",
        ),
    ],
};

static ONBOARDING_IT: OnboardingCopy = OnboardingCopy {
    title: "Configurazione iniziale di DisplayDeck",
    step_prefix: "Passo",
    welcome_heading: "Scegli la lingua",
    welcome_desc: "Seleziona la lingua per l'interfaccia e il menu nell'area di notifica.",
    appearance_heading: "Personalizza l'aspetto",
    appearance_desc: "Scegli tema, colore principale e dimensione del carattere.",
    startup_heading: "Avvio con Windows",
    startup_desc: "Imposta avvio automatico, massima priorità e ripristino audio.",
    ready_heading: "Tutto pronto",
    ready_desc: "Fai un tour guidato che evidenzia ogni area di DisplayDeck.",
    back_btn: "Indietro",
    next_btn: "Avanti",
    start_tour_btn: "Inizia tour",
    skip_tour_btn: "Inizia senza tour",
    tour_prev_btn: "Precedente",
    tour_next_btn: "Avanti",
    tour_finish_btn: "Fine",
    tour_steps: [
        (
            "1. Profili e stato dal vivo",
            "Qui a sinistra vedi lo stato attuale degli schermi e i profili salvati.",
        ),
        (
            "2. Barra superiore",
            "In alto a destra salvi profili, spegni gli schermi o apri le Impostazioni.",
        ),
        (
            "3. Azioni del profilo",
            "Qui sopra applichi il profilo selezionato o catturi il layout attuale di Windows.",
        ),
        (
            "4. Area visiva 2D",
            "Trascina i monitor in questa area per allineare la posizione esatta su Windows.",
        ),
        (
            "5. Ispettore schermo",
            "Modifica risoluzione, frequenza (Hz), orientamento, scala DPI o schermo principale.",
        ),
        (
            "6. Audio e scorciatoie",
            "Qui sotto colleghi i dispositivi audio e assegni scorciatoie globali.",
        ),
    ],
};

static ONBOARDING_NL: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Beginconfiguratie",
    step_prefix: "Stap",
    welcome_heading: "Kies je taal",
    welcome_desc: "Selecteer de taal voor de interface en het systeemvakmenu.",
    appearance_heading: "Uiterlijk aanpassen",
    appearance_desc: "Kies thema, accentkleur en lettergrootte voor prettig lezen.",
    startup_heading: "Opstarten met Windows",
    startup_desc: "Stel automatisch starten, hoge prioriteit en audioherstel in.",
    ready_heading: "Helemaal klaar",
    ready_desc: "Volg een rondleiding die elk onderdeel van DisplayDeck uitlicht.",
    back_btn: "Terug",
    next_btn: "Volgende",
    start_tour_btn: "Rondleiding starten",
    skip_tour_btn: "Starten zonder rondleiding",
    tour_prev_btn: "Vorige",
    tour_next_btn: "Volgende",
    tour_finish_btn: "Rondleiding voltooien",
    tour_steps: [
        (
            "1. Profielen en live-status",
            "Links zie je de huidige status van je schermen en alle opgeslagen profielen.",
        ),
        (
            "2. Bovenste actiebalk",
            "Rechtsboven maak je een nieuw profiel, schakel je schermen uit of open je Instellingen.",
        ),
        (
            "3. Profiel- en indelingacties",
            "Hierboven pas je het gekozen profiel toe of neem je de huidige Windows-indeling over.",
        ),
        (
            "4. Interactief 2D-werkvlak",
            "Sleep monitoren om hun exacte Windows-positie uit te lijnen of dubbelklik op een uitgeschakeld scherm.",
        ),
        (
            "5. Scherminspectie",
            "Pas resolutie, vernieuwingsfrequentie (Hz), rotatie, DPI-schaal of hoofdscherm aan.",
        ),
        (
            "6. Audio en globale sneltoetsen",
            "Onderaan koppel je audioapparaten en wijs je globale sneltoetsen toe.",
        ),
    ],
};

static ONBOARDING_PL: OnboardingCopy = OnboardingCopy {
    title: "Pierwsza konfiguracja DisplayDeck",
    step_prefix: "Krok",
    welcome_heading: "Wybierz język",
    welcome_desc: "Wybierz język interfejsu oraz menu w zasobniku systemowym.",
    appearance_heading: "Dostosuj wygląd",
    appearance_desc: "Wybierz motyw, kolor akcentu i rozmiar czcionki dla wygody czytania.",
    startup_heading: "Uruchamianie z Windows",
    startup_desc: "Ustaw autostart, wysoki priorytet oraz przywracanie dźwięku profilu.",
    ready_heading: "Wszystko gotowe",
    ready_desc: "Przejdź przewodnik po interfejsie lub zacznij od razu.",
    back_btn: "Wstecz",
    next_btn: "Dalej",
    start_tour_btn: "Rozpocznij przewodnik",
    skip_tour_btn: "Zacznij bez przewodnika",
    tour_prev_btn: "Poprzedni",
    tour_next_btn: "Dalej",
    tour_finish_btn: "Zakończ przewodnik",
    tour_steps: [
        (
            "1. Profile i stan na żywo",
            "Po lewej stronie widzisz bieżący stan ekranów oraz wszystkie zapisane profile.",
        ),
        (
            "2. Górny pasek akcji",
            "W prawym górnym rogu zapiszesz profil, wyłączysz monitory lub otworzysz Ustawienia.",
        ),
        (
            "3. Akcje profilu i układu",
            "Tutaj zastosujesz wybrany profil lub przechwycisz obecny układ systemu Windows.",
        ),
        (
            "4. Interaktywny podgląd 2D",
            "Przeciągaj monitory, aby dopasować ich położenie w Windows, lub kliknij dwukrotnie wyłączony ekran.",
        ),
        (
            "5. Inspektor ekranu",
            "Dostosuj rozdzielczość, odświeżanie (Hz), orientację, skalowanie DPI lub główny ekran.",
        ),
        (
            "6. Dźwięk i skróty globalne",
            "Na dole przypiszesz wyjścia audio oraz globalne skróty klawiszowe.",
        ),
    ],
};

static ONBOARDING_RU: OnboardingCopy = OnboardingCopy {
    title: "Начальная настройка DisplayDeck",
    step_prefix: "Шаг",
    welcome_heading: "Выберите язык",
    welcome_desc: "Выберите язык интерфейса и меню в системном трее.",
    appearance_heading: "Настройте внешний вид",
    appearance_desc: "Выберите тему, акцентный цвет и размер шрифта для комфортного чтения.",
    startup_heading: "Запуск с Windows",
    startup_desc: "Настройте автозапуск, высокий приоритет и автоматическое восстановление звука.",
    ready_heading: "Всё готово к работе",
    ready_desc: "Пройдите интерактивный тур по интерфейсу или приступайте сразу.",
    back_btn: "Назад",
    next_btn: "Далее",
    start_tour_btn: "Начать тур",
    skip_tour_btn: "Начать без тура",
    tour_prev_btn: "Назад",
    tour_next_btn: "Далее",
    tour_finish_btn: "Завершить тур",
    tour_steps: [
        (
            "1. Профили и текущее состояние",
            "Слева отображаются подключённые экраны и все сохранённые профили.",
        ),
        (
            "2. Верхняя панель действий",
            "Справа вверху можно сохранить профиль, выключить мониторы или открыть Настройки.",
        ),
        (
            "3. Управление профилем",
            "Здесь можно применить выбранный профиль или захватить текущую раскладку Windows.",
        ),
        (
            "4. Интерактивная 2D-сцена",
            "Перетаскивайте мониторы для точного выравнивания в Windows или дважды щёлкните отключённый экран.",
        ),
        (
            "5. Инспектор экрана",
            "Настройте разрешение, частоту (Гц), ориентацию, масштаб DPI или основной дисплей.",
        ),
        (
            "6. Аудио и горячие клавиши",
            "Внизу привязываются аудиоустройства и глобальные сочетания клавиш.",
        ),
    ],
};

static ONBOARDING_UK: OnboardingCopy = OnboardingCopy {
    title: "Початкове налаштування DisplayDeck",
    step_prefix: "Крок",
    welcome_heading: "Оберіть мову",
    welcome_desc: "Виберіть мову інтерфейсу та меню в системному треї.",
    appearance_heading: "Налаштуйте вигляд",
    appearance_desc: "Оберіть тему, колір акценту та розмір шрифту для зручного читання.",
    startup_heading: "Запуск із Windows",
    startup_desc: "Налаштуйте автозапуск, високий пріоритет і відновлення звуку профілю.",
    ready_heading: "Усе готово до роботи",
    ready_desc: "Пройдіть короткий інтерактивний тур інтерфейсом або почніть одразу.",
    back_btn: "Назад",
    next_btn: "Далі",
    start_tour_btn: "Почати тур",
    skip_tour_btn: "Почати без туру",
    tour_prev_btn: "Назад",
    tour_next_btn: "Далі",
    tour_finish_btn: "Завершити тур",
    tour_steps: [
        (
            "1. Профілі та поточний стан",
            "Ліворуч показано стан ваших екранів і всі збережені профілі.",
        ),
        (
            "2. Верхня панель дій",
            "Угорі праворуч можна зберегти профіль, вимкнути монітори або відкрити Налаштування.",
        ),
        (
            "3. Керування профілем",
            "Тут застосовується вибраний профіль або захоплюється поточне розташування Windows.",
        ),
        (
            "4. Інтерактивна 2D-сцена",
            "Перетягуйте монітори для вирівнювання в Windows або двічі клацніть вимкнений екран.",
        ),
        (
            "5. Інспектор екрана",
            "Налаштуйте роздільну здатність, частоту (Гц), орієнтацію, масштаб DPI чи головний дисплей.",
        ),
        (
            "6. Аудіо та гарячі клавіші",
            "Унизу прив'язуються аудіопристрої та глобальні комбінації клавіш.",
        ),
    ],
};

static ONBOARDING_TR: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck İlk Kurulum",
    step_prefix: "Adım",
    welcome_heading: "Dilinizi seçin",
    welcome_desc: "Arayüz ve sistem tepsisi menüsü için dili seçin.",
    appearance_heading: "Görünümü özelleştirin",
    appearance_desc: "Rahat okuma için tema, vurgu rengi ve yazı tipi boyutunu seçin.",
    startup_heading: "Windows başlangıcı",
    startup_desc: "Otomatik başlatma, yüksek öncelik ve profil sesini geri yükleme ayarlarını seçin.",
    ready_heading: "Başlamaya hazırsınız",
    ready_desc: "Her bölümü vurgulayan rehberli turu başlatın veya doğrudan kullanmaya başlayın.",
    back_btn: "Geri",
    next_btn: "İleri",
    start_tour_btn: "Rehberli turu başlat",
    skip_tour_btn: "Tur olmadan başla",
    tour_prev_btn: "Önceki",
    tour_next_btn: "Sonraki",
    tour_finish_btn: "Turu bitir",
    tour_steps: [
        (
            "1. Profiller ve Canlı Durum",
            "Solda canlı ekran durumunu ve kayıtlı tüm profillerinizi görebilirsiniz.",
        ),
        (
            "2. Üst Eylem Çubuğu",
            "Sağ üstte profil kaydedebilir, monitörleri kapatabilir veya Ayarları açabilirsiniz.",
        ),
        (
            "3. Profil ve Düzen Kontrolleri",
            "Burada seçili profili uygulayabilir veya mevcut Windows düzenini yakalayabilirsiniz.",
        ),
        (
            "4. Etkileşimli 2D Sahne",
            "Windows koordinatlarını hizalamak için monitörleri sürükleyin veya kapalı ekrana çift tıklayın.",
        ),
        (
            "5. Ekran Denetçisi",
            "Çözünürlük, yenileme hızı (Hz), yönlendirme, DPI ölçeği veya birincil ekranı ayarlayın.",
        ),
        (
            "6. Ses ve Genel Kısayollar",
            "Altta ses çıkış cihazlarını bağlayın ve genel klavye kısayolları atayın.",
        ),
    ],
};

static ONBOARDING_SV: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Första konfiguration",
    step_prefix: "Steg",
    welcome_heading: "Välj ditt språk",
    welcome_desc: "Välj språk för gränssnittet och systemfältets meny.",
    appearance_heading: "Anpassa utseende",
    appearance_desc: "Välj tema, accentfärg och teckenstorlek för bekväm läsning.",
    startup_heading: "Windows-start",
    startup_desc: "Välj autostart, hög prioritet och automatisk ljudåterställning.",
    ready_heading: "Allt är klart",
    ready_desc: "Ta en guidad tur som visar varje del av DisplayDeck, eller börja direkt.",
    back_btn: "Tillbaka",
    next_btn: "Nästa",
    start_tour_btn: "Starta guidad tur",
    skip_tour_btn: "Starta utan tur",
    tour_prev_btn: "Föregående",
    tour_next_btn: "Nästa",
    tour_finish_btn: "Avsluta tur",
    tour_steps: [
        (
            "1. Profiler och livestatus",
            "Till vänster ser du aktuell skärmstatus och alla sparade profiler.",
        ),
        (
            "2. Övre åtgärdsraden",
            "Längst upp till höger sparar du profiler, stänger av skärmar eller öppnar Inställningar.",
        ),
        (
            "3. Profil- och layoutkontroller",
            "Här uppe tillämpar du vald profil eller hämtar din nuvarande Windows-layout.",
        ),
        (
            "4. Interaktiv 2D-vy",
            "Dra skärmar för att matcha Windows-positioner eller dubbelklicka på en avstängd skärm.",
        ),
        (
            "5. Skärminspektör",
            "Justera upplösning, uppdateringsfrekvens (Hz), orientering, DPI-skala eller primär skärm.",
        ),
        (
            "6. Ljud och globala kortkommandon",
            "Här nere kopplar du ljudenheter och tilldelar globala kortkommandon.",
        ),
    ],
};

static ONBOARDING_ID: OnboardingCopy = OnboardingCopy {
    title: "Pengaturan Awal DisplayDeck",
    step_prefix: "Langkah",
    welcome_heading: "Pilih bahasa Anda",
    welcome_desc: "Pilih bahasa untuk antarmuka utama dan menu baki sistem.",
    appearance_heading: "Sesuaikan tampilan",
    appearance_desc: "Pilih tema, warna aksen, dan ukuran font agar nyaman dibaca.",
    startup_heading: "Startup Windows",
    startup_desc: "Atur mulai otomatis, prioritas tinggi, dan pemulihan audio profil.",
    ready_heading: "Siap digunakan",
    ready_desc: "Ikuti tur panduan yang menyorot setiap bagian DisplayDeck, atau langsung mulai.",
    back_btn: "Kembali",
    next_btn: "Lanjut",
    start_tour_btn: "Mulai tur panduan",
    skip_tour_btn: "Mulai tanpa tur",
    tour_prev_btn: "Sebelumnya",
    tour_next_btn: "Berikutnya",
    tour_finish_btn: "Selesai",
    tour_steps: [
        (
            "1. Profil dan Status Langsung",
            "Di sebelah kiri terlihat status layar saat ini dan semua profil tersimpan.",
        ),
        (
            "2. Bilah Aksi Atas",
            "Di kanan atas Anda dapat menyimpan profil baru, mematikan monitor, atau membuka Pengaturan.",
        ),
        (
            "3. Kontrol Profil dan Tata Letak",
            "Di bagian atas ini Anda menerapkan profil terpilih atau mengambil tata letak Windows saat ini.",
        ),
        (
            "4. Kanvas Visual 2D",
            "Seret monitor untuk menyelaraskan posisi Windows atau klik dua kali layar nonaktif.",
        ),
        (
            "5. Inspektur Layar",
            "Atur resolusi, refresh rate (Hz), orientasi, skala DPI, atau tetapkan sebagai layar utama.",
        ),
        (
            "6. Audio dan Pintasan Global",
            "Di bawah ini Anda menghubungkan perangkat audio dan mengatur pintasan keyboard global.",
        ),
    ],
};

static ONBOARDING_JA: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck 初期設定",
    step_prefix: "ステップ",
    welcome_heading: "言語を選択",
    welcome_desc: "メイン画面とタスクトレイメニューの表示言語を選びます。",
    appearance_heading: "外観をカスタマイズ",
    appearance_desc: "読みやすいテーマ、アクセントカラー、フォントサイズを選択します。",
    startup_heading: "Windows 起動時設定",
    startup_desc: "自動起動、高優先度起動、プロファイル音声の自動復元を設定します。",
    ready_heading: "準備完了",
    ready_desc: "各機能を強調表示するガイドツアーを始めるか、そのまま使い始められます。",
    back_btn: "戻る",
    next_btn: "次へ",
    start_tour_btn: "ガイドツアーを開始",
    skip_tour_btn: "ツアーなしで開始",
    tour_prev_btn: "前へ",
    tour_next_btn: "次へ",
    tour_finish_btn: "ツアーを終了",
    tour_steps: [
        (
            "1. プロファイルと現在の状態",
            "左側には現在のモニター状態と保存済みプロファイルが表示されます。",
        ),
        (
            "2. 上部アクションバー",
            "右上で新規プロファイル保存、モニター電源オフ、設定画面の起動ができます。",
        ),
        (
            "3. プロファイルと配置操作",
            "上部では選択したプロファイルの適用や現在の Windows 配置の取り込みができます。",
        ),
        (
            "4. インタラクティブ 2D ステージ",
            "モニターをドラッグして位置を合わせたり、無効な画面をダブルクリックで有効化できます。",
        ),
        (
            "5. ディスプレイインスペクター",
            "解像度、リフレッシュレート (Hz)、向き、DPI スケール、メインディスプレイを設定します。",
        ),
        (
            "6. 音声とグローバルホットキー",
            "下部で音声出力デバイスとグローバルショートカットキーを割り当てます。",
        ),
    ],
};

static ONBOARDING_ZH: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck 初始设置",
    step_prefix: "步骤",
    welcome_heading: "选择语言",
    welcome_desc: "选择主界面和系统托盘菜单的显示语言。",
    appearance_heading: "自定义外观",
    appearance_desc: "选择主题、强调色和字体大小以获得舒适的阅读体验。",
    startup_heading: "Windows 启动设置",
    startup_desc: "配置是否开机自启、使用高优先级启动以及自动恢复音频。",
    ready_heading: "准备就绪",
    ready_desc: "您可以观看高亮展示各区域的引导教程，或直接开始使用。",
    back_btn: "上一步",
    next_btn: "下一步",
    start_tour_btn: "开始引导教程",
    skip_tour_btn: "跳过教程",
    tour_prev_btn: "上一步",
    tour_next_btn: "下一步",
    tour_finish_btn: "完成教程",
    tour_steps: [
        (
            "1. 配置文件与实时状态",
            "左侧显示当前显示器状态以及所有已保存的配置文件。",
        ),
        (
            "2. 顶部操作栏",
            "右上角可保存当前配置为新文件、关闭显示器或打开设置。",
        ),
        (
            "3. 配置文件操作",
            "上方可应用所选配置文件、捕获当前 Windows 布局或快速切换模式。",
        ),
        (
            "4. 2D 交互画布",
            "拖动显示器以匹配 Windows 坐标，或双击已禁用的屏幕来启用它。",
        ),
        (
            "5. 显示器检查器",
            "调整分辨率、刷新率 (Hz)、方向、DPI 缩放或设为主显示器。",
        ),
        (
            "6. 音频与全局快捷键",
            "下方可绑定音频输出设备并分配全局键盘快捷键。",
        ),
    ],
};

static ONBOARDING_KO: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck 초기 설정",
    step_prefix: "단계",
    welcome_heading: "언어 선택",
    welcome_desc: "기본 화면과 시스템 트레이 메뉴의 언어를 선택하세요.",
    appearance_heading: "모양 사용자 지정",
    appearance_desc: "편안한 가독성을 위해 테마, 강조 색상, 글꼴 크기를 선택하세요.",
    startup_heading: "Windows 시작 설정",
    startup_desc: "자동 시작, 높은 우선순위 실행 및 프로필 오디오 복원을 설정합니다.",
    ready_heading: "시작할 준비가 되었습니다",
    ready_desc: "각 영역을 강조해 주는 안내 투어를 진행하거나 바로 시작할 수 있습니다.",
    back_btn: "뒤로",
    next_btn: "다음",
    start_tour_btn: "안내 투어 시작",
    skip_tour_btn: "투어 없이 시작",
    tour_prev_btn: "이전",
    tour_next_btn: "다음",
    tour_finish_btn: "투어 완료",
    tour_steps: [
        (
            "1. 프로필 및 실시간 상태",
            "왼쪽에서 현재 디스플레이 상태와 저장된 모든 프로필을 확인할 수 있습니다.",
        ),
        (
            "2. 상단 작업 표시줄",
            "오른쪽 상단에서 새 프로필 저장, 모니터 끄기 또는 설정 열기를 할 수 있습니다.",
        ),
        (
            "3. 프로필 및 레이아웃 제어",
            "위쪽에서 선택한 프로필을 적용하거나 현재 Windows 배치를 가져올 수 있습니다.",
        ),
        (
            "4. 대화형 2D 스테이지",
            "모니터를 드래그해 Windows 좌표를 맞추거나 비활성 화면을 두 번 클릭해 켜세요.",
        ),
        (
            "5. 디스플레이 관리자",
            "해상도, 주사율(Hz), 방향, DPI 배율 또는 주 모니터를 설정합니다.",
        ),
        (
            "6. 오디오 및 전역 단축키",
            "아래에서 오디오 출력 장치와 전역 키보드 단축키를 지정합니다.",
        ),
    ],
};

static ONBOARDING_CS: OnboardingCopy = OnboardingCopy {
    title: "Počáteční nastavení DisplayDeck",
    step_prefix: "Krok",
    welcome_heading: "Vyberte jazyk",
    welcome_desc: "Zvolte jazyk rozhraní a nabídky v oznamovací oblasti.",
    appearance_heading: "Přizpůsobit vzhled",
    appearance_desc: "Vyberte motiv, barvu zvýraznění a velikost písma.",
    startup_heading: "Spuštění s Windows",
    startup_desc: "Nastavte automatické spuštění, vysokou prioritu a obnovu zvuku.",
    ready_heading: "Vše je připraveno",
    ready_desc: "Spusťte komentovanou prohlídku rozhraní nebo začněte rovnou.",
    back_btn: "Zpět",
    next_btn: "Další",
    start_tour_btn: "Spustit prohlídku",
    skip_tour_btn: "Začít bez prohlídky",
    tour_prev_btn: "Předchozí",
    tour_next_btn: "Další",
    tour_finish_btn: "Dokončit prohlídku",
    tour_steps: [
        (
            "1. Profily a živý stav",
            "Vlevo vidíte aktuální stav obrazovek a všechny uložené profily.",
        ),
        (
            "2. Horní lišta akcí",
            "Vpravo nahoře uložíte profil, vypnete monitory nebo otevřete Nastavení.",
        ),
        (
            "3. Ovládání profilu",
            "Nahoře použijete vybraný profil nebo zachytíte aktuální rozložení Windows.",
        ),
        (
            "4. Interaktivní 2D plocha",
            "Přetahujte monitory pro zarovnání pozice ve Windows nebo poklepejte na vypnutou obrazovku.",
        ),
        (
            "5. Inspektor obrazovky",
            "Upravte rozlišení, obnovovací frekvenci (Hz), orientaci, DPI nebo hlavní monitor.",
        ),
        (
            "6. Zvuk a globální zkratky",
            "Dole přiřadíte zvukové výstupy a globální klávesové zkratky.",
        ),
    ],
};

static ONBOARDING_RO: OnboardingCopy = OnboardingCopy {
    title: "Configurare inițială DisplayDeck",
    step_prefix: "Pasul",
    welcome_heading: "Alege limba",
    welcome_desc: "Selectează limba pentru interfață și meniul din zona de notificare.",
    appearance_heading: "Personalizează aspectul",
    appearance_desc: "Alege tema, culoarea de accent și dimensiunea fontului.",
    startup_heading: "Pornire cu Windows",
    startup_desc: "Configurează pornirea automată, prioritatea ridicată și restaurarea audio.",
    ready_heading: "Totul este pregătit",
    ready_desc: "Poți parcurge un tur ghidat care evidențiază fiecare zonă sau poți începe direct.",
    back_btn: "Înapoi",
    next_btn: "Înainte",
    start_tour_btn: "Începe turul ghidat",
    skip_tour_btn: "Începe fără tur",
    tour_prev_btn: "Anterior",
    tour_next_btn: "Următor",
    tour_finish_btn: "Finalizează turul",
    tour_steps: [
        (
            "1. Profiluri și stare live",
            "În stânga vezi starea actuală a ecranelor și toate profilurile salvate.",
        ),
        (
            "2. Bara superioară",
            "Sus în dreapta salvezi un profil nou, oprești monitoarele sau deschizi Setările.",
        ),
        (
            "3. Controale profil",
            "Aici sus aplici profilul selectat sau capturezi aranjarea curentă din Windows.",
        ),
        (
            "4. Scenă vizuală 2D",
            "Trage monitoarele pentru a alinia coordonatele în Windows sau dă dublu clic pe un ecran oprit.",
        ),
        (
            "5. Inspector ecran",
            "Ajustează rezoluția, rata de reîmprospătare (Hz), orientarea, scara DPI sau ecranul principal.",
        ),
        (
            "6. Audio și taste rapide",
            "Mai jos asociezi dispozitivele audio și configurezi scurtături globale.",
        ),
    ],
};

static ONBOARDING_HU: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Kezdeti beállítás",
    step_prefix: "Lépés",
    welcome_heading: "Válassz nyelvet",
    welcome_desc: "Válaszd ki a felület és a tálca menüjének nyelvét.",
    appearance_heading: "Megjelenés testreszabása",
    appearance_desc: "Válassz témát, kiemelő színt és betűméretet a kényelmes olvasáshoz.",
    startup_heading: "Indítás a Windows rendszerrel",
    startup_desc: "Állítsd be az automatikus indítást, a magas prioritást és a hang visszaállítását.",
    ready_heading: "Minden készen áll",
    ready_desc: "Indíts egy bemutató túrát, vagy kezdj el dolgozni azonnal.",
    back_btn: "Vissza",
    next_btn: "Tovább",
    start_tour_btn: "Bemutató indítása",
    skip_tour_btn: "Indítás bemutató nélkül",
    tour_prev_btn: "Előző",
    tour_next_btn: "Következő",
    tour_finish_btn: "Befejezés",
    tour_steps: [
        (
            "1. Profilok és élő állapot",
            "Bal oldalon láthatod a kijelzők aktuális állapotát és az összes mentett profilt.",
        ),
        (
            "2. Felső műveletsor",
            "Jobb felül menthetsz új profilt, kikapcsolhatod a monitorokat vagy megnyithatod a Beállításokat.",
        ),
        (
            "3. Profilvezérlők",
            "Itt felül alkalmazhatod a kiválasztott profilt vagy rögzítheted a jelenlegi Windows-elrendezést.",
        ),
        (
            "4. Interaktív 2D nézet",
            "Húzd a monitorokat a pontos Windows-pozíció beállításához, vagy kattints duplán egy kikapcsolt kijelzőre.",
        ),
        (
            "5. Kijelzővizsgáló",
            "Módosítsd a felbontást, frissítési gyakoriságot (Hz), tájolást, DPI-skálát vagy az elsődleges kijelzőt.",
        ),
        (
            "6. Hang és globális gyorsbillentyűk",
            "Alul hangeszközöket és globális billentyűparancsokat rendelhetsz hozzá.",
        ),
    ],
};

static ONBOARDING_EL: OnboardingCopy = OnboardingCopy {
    title: "Αρχική ρύθμιση DisplayDeck",
    step_prefix: "Βήμα",
    welcome_heading: "Επιλέξτε γλώσσα",
    welcome_desc: "Επιλέξτε τη γλώσσα της διεπαφής και του μενού περιοχής ειδοποιήσεων.",
    appearance_heading: "Προσαρμογή εμφάνισης",
    appearance_desc: "Επιλέξτε θέμα, χρώμα έμφασης και μέγεθος γραμματοσειράς.",
    startup_heading: "Εκκίνηση με τα Windows",
    startup_desc: "Ορίστε αυτόματη εκκίνηση, υψηλή προτεραιότητα και επαναφορά ήχου.",
    ready_heading: "Όλα έτοιμα",
    ready_desc: "Ξεκινήστε μια δυναμική ξενάγηση ή προχωρήστε απευθείας.",
    back_btn: "Πίσω",
    next_btn: "Επόμενο",
    start_tour_btn: "Έναρξη ξενάγησης",
    skip_tour_btn: "Έναρξη χωρίς ξενάγηση",
    tour_prev_btn: "Προηγούμενο",
    tour_next_btn: "Επόμενο",
    tour_finish_btn: "Τέλος ξενάγησης",
    tour_steps: [
        (
            "1. Προφίλ και ζωντανή κατάσταση",
            "Αριστερά βλέπετε την τρέχουσα κατάσταση των οθονών και όλα τα αποθηκευμένα προφίλ.",
        ),
        (
            "2. Επάνω γραμμή ενεργειών",
            "Επάνω δεξιά αποθηκεύετε νέο προφίλ, απενεργοποιείτε οθόνες ή ανοίγετε τις Ρυθμίσεις.",
        ),
        (
            "3. Έλεγχος προφίλ",
            "Εδώ εφαρμόζετε το επιλεγμένο προφίλ ή καταγράφετε την τρέχουσα διάταξη των Windows.",
        ),
        (
            "4. Διαδραστική 2D σκηνή",
            "Σύρετε τις οθόνες για ευθυγράμμιση στα Windows ή κάντε διπλό κλικ σε απενεργοποιημένη οθόνη.",
        ),
        (
            "5. Επιθεωρητής οθόνης",
            "Ρυθμίστε ανάλυση, ρυθμό ανανέωσης (Hz), προσανατολισμό, κλίμακα DPI ή κύρια οθόνη.",
        ),
        (
            "6. Ήχος και καθολικές συντομεύσεις",
            "Κάτω συνδέετε συσκευές ήχου και ορίζετε καθολικές συντομεύσεις πληκτρολογίου.",
        ),
    ],
};

static ONBOARDING_VI: OnboardingCopy = OnboardingCopy {
    title: "Thiết lập ban đầu DisplayDeck",
    step_prefix: "Bước",
    welcome_heading: "Chọn ngôn ngữ",
    welcome_desc: "Chọn ngôn ngữ cho giao diện chính và menu khay hệ thống.",
    appearance_heading: "Tùy chỉnh giao diện",
    appearance_desc: "Chọn chủ đề, màu nhấn và cỡ chữ để đọc thoải mái.",
    startup_heading: "Khởi động cùng Windows",
    startup_desc: "Thiết lập tự động chạy, ưu tiên cao và tự động khôi phục âm thanh.",
    ready_heading: "Sẵn sàng sử dụng",
    ready_desc: "Tham gia hướng dẫn trực quan từng khu vực hoặc bắt đầu ngay.",
    back_btn: "Quay lại",
    next_btn: "Tiếp theo",
    start_tour_btn: "Bắt đầu hướng dẫn",
    skip_tour_btn: "Bắt đầu ngay",
    tour_prev_btn: "Trước",
    tour_next_btn: "Tiếp",
    tour_finish_btn: "Hoàn tất",
    tour_steps: [
        (
            "1. Hồ sơ và trạng thái trực tiếp",
            "Bên trái hiển thị trạng thái màn hình hiện tại và tất cả hồ sơ đã lưu.",
        ),
        (
            "2. Thanh tác vụ trên cùng",
            "Ở góc trên bên phải, bạn lưu hồ sơ mới, tắt màn hình hoặc mở Cài đặt.",
        ),
        (
            "3. Điều khiển hồ sơ",
            "Tại đây bạn áp dụng hồ sơ đã chọn hoặc chụp lại bố cục Windows hiện tại.",
        ),
        (
            "4. Khung hiển thị 2D",
            "Kéo các màn hình để căn chỉnh tọa độ Windows hoặc nhấp đúp màn hình tắt để bật lại.",
        ),
        (
            "5. Trình kiểm tra màn hình",
            "Điều chỉnh độ phân giải, tần số quét (Hz), hướng, tỷ lệ DPI hoặc đặt làm màn hình chính.",
        ),
        (
            "6. Âm thanh và phím tắt",
            "Bên dưới bạn gán thiết bị phát âm thanh và phím tắt toàn cục.",
        ),
    ],
};

static ONBOARDING_NB: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Førstegangsoppsett",
    step_prefix: "Steg",
    welcome_heading: "Velg språk",
    welcome_desc: "Velg språk for grensesnittet og systemstatusfeltmenyen.",
    appearance_heading: "Tilpass utseende",
    appearance_desc: "Velg tema, aksentfarge og skriftstørrelse for behagelig lesing.",
    startup_heading: "Windows-oppstart",
    startup_desc: "Velg automatisk oppstart, høy prioritet og gjenoppretting av profillyd.",
    ready_heading: "Klar til bruk",
    ready_desc: "Ta en guidet omvisning som fremhever hvert område, eller hopp rett inn.",
    back_btn: "Tilbake",
    next_btn: "Neste",
    start_tour_btn: "Start guidet tur",
    skip_tour_btn: "Start uten tur",
    tour_prev_btn: "Forrige",
    tour_next_btn: "Neste",
    tour_finish_btn: "Fullfør tur",
    tour_steps: [
        (
            "1. Profiler og sanntidsstatus",
            "Til venstre ser du gjeldende skjermstatus og alle lagrede profiler.",
        ),
        (
            "2. Øverste handlingslinje",
            "Øverst til høyre lagrer du nye profiler, slår av skjermer eller åpner Innstillinger.",
        ),
        (
            "3. Profilkontroller",
            "Her oppe bruker du valgt profil eller henter gjeldende Windows-oppsett.",
        ),
        (
            "4. Interaktiv 2D-scene",
            "Dra skjermer for å matche Windows-koordinater eller dobbeltklikk en deaktivert skjerm.",
        ),
        (
            "5. Skjerminspektør",
            "Juster oppløsning, oppdateringsfrekvens (Hz), retning, DPI-skala eller hovedskjerm.",
        ),
        (
            "6. Lyd og globale hurtigtaster",
            "Nederst kobler du lydenheter og tildeler globale tastatursnarveier.",
        ),
    ],
};

static ONBOARDING_DA: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Første opsætning",
    step_prefix: "Trin",
    welcome_heading: "Vælg dit sprog",
    welcome_desc: "Vælg sprog for brugerfladen og menuen i systembakken.",
    appearance_heading: "Tilpas udseende",
    appearance_desc: "Vælg tema, accentfarve og skriftstørrelse for behagelig læsning.",
    startup_heading: "Windows-start",
    startup_desc: "Indstil automatisk start, høj prioritet og gendannelse af profillyd.",
    ready_heading: "Klar til at gå i gang",
    ready_desc: "Tag en guidet tur, der fremhæver hvert område, eller gå direkte i gang.",
    back_btn: "Tilbage",
    next_btn: "Næste",
    start_tour_btn: "Start guidet tur",
    skip_tour_btn: "Start uden tur",
    tour_prev_btn: "Forrige",
    tour_next_btn: "Næste",
    tour_finish_btn: "Afslut tur",
    tour_steps: [
        (
            "1. Profiler og live-status",
            "Til venstre ser du skærmenes aktuelle status og alle gemte profiler.",
        ),
        (
            "2. Øverste handlingslinje",
            "Øverst til højre gemmer du nye profiler, slukker skærme eller åbner Indstillinger.",
        ),
        (
            "3. Profilkontroller",
            "Heroppe anvender du den valgte profil eller henter dit nuværende Windows-layout.",
        ),
        (
            "4. Interaktiv 2D-scene",
            "Træk skærme for at matche Windows-koordinater eller dobbeltklik på en slukket skærm.",
        ),
        (
            "5. Skærminspektør",
            "Tilpas opløsning, opdateringshastighed (Hz), retning, DPI-skalering eller primær skærm.",
        ),
        (
            "6. Lyd og globale genveje",
            "Nederst tilknytter du lydenheder og globale tastaturgenveje.",
        ),
    ],
};

static ONBOARDING_FI: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Alkumääritys",
    step_prefix: "Vaihe",
    welcome_heading: "Valitse kieli",
    welcome_desc: "Valitse käyttöliittymän ja ilmaisinalueen valikon kieli.",
    appearance_heading: "Mukauta ulkoasua",
    appearance_desc: "Valitse teema, korostusväri ja fonttikoko miellyttävään lukemiseen.",
    startup_heading: "Windowsin käynnistys",
    startup_desc: "Määritä automaattinen käynnistys, korkea tärkeysaste ja äänen palautus.",
    ready_heading: "Kaikki valmista",
    ready_desc: "Aloita ohjattu esittely, joka korostaa käyttöliittymän osat, tai siirry suoraan käyttöön.",
    back_btn: "Takaisin",
    next_btn: "Seuraava",
    start_tour_btn: "Aloita opastettu kierros",
    skip_tour_btn: "Aloita ilman kierrosta",
    tour_prev_btn: "Edellinen",
    tour_next_btn: "Seuraava",
    tour_finish_btn: "Lopeta kierros",
    tour_steps: [
        (
            "1. Profiilit ja reaaliaikatila",
            "Vasemmalla näet näyttöjen nykyisen tilan ja kaikki tallennetut profiilit.",
        ),
        (
            "2. Ylätoimintopalkki",
            "Oikeassa yläkulmassa tallennat profiilin, sammutat näytöt tai avaat Asetukset.",
        ),
        (
            "3. Profiiliohjaimet",
            "Ylhäällä otat valitun profiilin käyttöön tai tallennat nykyisen Windows-asettelun.",
        ),
        (
            "4. Interaktiivinen 2D-näkymä",
            "Vedä näyttöjä kohdistaaksesi Windows-koordinaatit tai kaksoisnapsauta sammutettua näyttöä.",
        ),
        (
            "5. Näytön tarkastaja",
            "Säädä tarkkuus, virkistystaajuus (Hz), suunta, DPI-skaalaus tai ensisijainen näyttö.",
        ),
        (
            "6. Ääni ja yleiset pikanäppäimet",
            "Alhaalla liität äänilaitteet ja määrität yleiset pikanäppäimet.",
        ),
    ],
};

static ONBOARDING_SK: OnboardingCopy = OnboardingCopy {
    title: "Úvodné nastavenie DisplayDeck",
    step_prefix: "Krok",
    welcome_heading: "Vyberte jazyk",
    welcome_desc: "Zvoľte jazyk rozhrania a ponuky v systémovej lište.",
    appearance_heading: "Prispôsobiť vzhľad",
    appearance_desc: "Vyberte motív, farbu zvýraznenia a veľkosť písma.",
    startup_heading: "Spustenie so systémom Windows",
    startup_desc: "Nastavte automatické spustenie, vysokú prioritu a obnovenie zvuku.",
    ready_heading: "Všetko je pripravené",
    ready_desc: "Spustite dynamickú prehliadku rozhrania alebo začnite ihneď.",
    back_btn: "Späť",
    next_btn: "Ďalej",
    start_tour_btn: "Spustiť prehliadku",
    skip_tour_btn: "Začať bez prehliadky",
    tour_prev_btn: "Predchádzajúci",
    tour_next_btn: "Ďalej",
    tour_finish_btn: "Dokončiť prehliadku",
    tour_steps: [
        (
            "1. Profily a živý stav",
            "Vľavo vidíte aktuálny stav obrazoviek a všetky uložené profily.",
        ),
        (
            "2. Horný panel akcií",
            "Vpravo hore uložíte profil, vypnete monitory alebo otvoríte Nastavenia.",
        ),
        (
            "3. Ovládanie profilu",
            "Tu hore použijete vybraný profil alebo zachytíte aktuálne rozloženie Windows.",
        ),
        (
            "4. Interaktívna 2D plocha",
            "Ťahaním monitorov zarovnáte ich polohu vo Windows alebo dvojklikom zapnete vypnutú obrazovku.",
        ),
        (
            "5. Inšpektor obrazovky",
            "Upravte rozlíšenie, frekvenciu (Hz), orientáciu, DPI alebo hlavný monitor.",
        ),
        (
            "6. Zvuk a globálne skratky",
            "Dole priradíte zvukové výstupy a globálne klávesové skratky.",
        ),
    ],
};

static ONBOARDING_HR: OnboardingCopy = OnboardingCopy {
    title: "Početno postavljanje DisplayDecka",
    step_prefix: "Korak",
    welcome_heading: "Odaberite jezik",
    welcome_desc: "Odaberite jezik sučelja i izbornika u programskoj traci.",
    appearance_heading: "Prilagodite izgled",
    appearance_desc: "Odaberite temu, boju naglaska i veličinu fonta za ugodno čitanje.",
    startup_heading: "Pokretanje s Windowsom",
    startup_desc: "Postavite automatsko pokretanje, visoki prioritet i vraćanje zvuka profila.",
    ready_heading: "Spremni ste za početak",
    ready_desc: "Pokrenite dinamičan obilazak sučelja ili odmah počnite s radom.",
    back_btn: "Natrag",
    next_btn: "Dalje",
    start_tour_btn: "Pokreni obilazak",
    skip_tour_btn: "Počni bez obilaska",
    tour_prev_btn: "Prethodno",
    tour_next_btn: "Dalje",
    tour_finish_btn: "Završi obilazak",
    tour_steps: [
        (
            "1. Profili i stanje uživo",
            "Lijevo vidite trenutno stanje zaslona i sve spremljene profile.",
        ),
        (
            "2. Gornja traka radnji",
            "Gore desno spremate novi profil, isključujete monitore ili otvarate Postavke.",
        ),
        (
            "3. Kontrole profila",
            "Ovdje gore primjenjujete odabrani profil ili snimate trenutni Windows raspored.",
        ),
        (
            "4. Interaktivna 2D pozornica",
            "Povlačite monitore za usklađivanje Windows koordinata ili dvokliknite isključeni zaslon.",
        ),
        (
            "5. Inspektor zaslona",
            "Podesite razlučivost, osvježavanje (Hz), orijentaciju, DPI skalu ili glavni zaslon.",
        ),
        (
            "6. Zvuk i globalni prečaci",
            "Dolje povezujete audio uređaje i dodjeljujete globalne tipkovne prečace.",
        ),
    ],
};

static ONBOARDING_BG: OnboardingCopy = OnboardingCopy {
    title: "Начална настройка на DisplayDeck",
    step_prefix: "Стъпка",
    welcome_heading: "Изберете език",
    welcome_desc: "Изберете езика на интерфейса и менюто в системната лента.",
    appearance_heading: "Персонализиране на вида",
    appearance_desc: "Изберете тема, акцентен цвят и размер на шрифта.",
    startup_heading: "Стартиране с Windows",
    startup_desc: "Настройте автоматично стартиране, висок приоритет и възстановяване на звука.",
    ready_heading: "Всичко е готово",
    ready_desc: "Преминете през интерактивна обиколка или започнете веднага.",
    back_btn: "Назад",
    next_btn: "Напред",
    start_tour_btn: "Започни обиколка",
    skip_tour_btn: "Започни без обиколка",
    tour_prev_btn: "Предишна",
    tour_next_btn: "Следваща",
    tour_finish_btn: "Завърши обиколката",
    tour_steps: [
        (
            "1. Профили и състояние на живо",
            "Отляво виждате текущото състояние на екраните и всички запазени профили.",
        ),
        (
            "2. Горна лента с действия",
            "Горе вдясно запазвате профил, изключвате монитори или отваряте Настройки.",
        ),
        (
            "3. Управление на профила",
            "Тук горе прилагате избрания профил или заснемате текущата подредба в Windows.",
        ),
        (
            "4. Интерактивна 2D сцена",
            "Плъзгайте мониторите за подравняване в Windows или кликнете два пъти върху изключен екран.",
        ),
        (
            "5. Инспектор на екрана",
            "Настройте резолюция, опресняване (Hz), ориентация, DPI мащаб или основен екран.",
        ),
        (
            "6. Аудио и глобални клавиши",
            "Отдолу свързвате аудио устройства и задавате глобални клавишни комбинации.",
        ),
    ],
};

static ONBOARDING_SR: OnboardingCopy = OnboardingCopy {
    title: "Početno podešavanje DisplayDecka",
    step_prefix: "Korak",
    welcome_heading: "Izaberite jezik",
    welcome_desc: "Izaberite jezik interfejsa i menija u sistemskoj traci.",
    appearance_heading: "Prilagodite izgled",
    appearance_desc: "Izaberite temu, boju naglaska i veličinu fonta za lakše čitanje.",
    startup_heading: "Pokretanje sa Windowsom",
    startup_desc: "Podesite automatsko pokretanje, visoki prioritet i vraćanje zvuka profila.",
    ready_heading: "Sve je spremno",
    ready_desc: "Pokrenite dinamičan vodič kroz interfejs ili odmah počnite sa radom.",
    back_btn: "Nazad",
    next_btn: "Dalje",
    start_tour_btn: "Pokreni vodič",
    skip_tour_btn: "Počni bez vodiča",
    tour_prev_btn: "Prethodno",
    tour_next_btn: "Dalje",
    tour_finish_btn: "Završi vodič",
    tour_steps: [
        (
            "1. Profili i stanje uživo",
            "Levo vidite trenutno stanje ekrana i sve sačuvane profile.",
        ),
        (
            "2. Gornja traka radnji",
            "Gore desno čuvate novi profil, isključujete monitore ili otvarate Podešavanja.",
        ),
        (
            "3. Kontrole profila",
            "Ovde gore primenjujete izabrani profil ili snimate trenutni Windows raspored.",
        ),
        (
            "4. Interaktivna 2D scena",
            "Prevlačite monitore radi usklađivanja Windows koordinata ili dvokliknite isključeni ekran.",
        ),
        (
            "5. Inspektor ekrana",
            "Podesite rezoluciju, osvežavanje (Hz), orijentaciju, DPI skalu ili glavni ekran.",
        ),
        (
            "6. Zvuk i globalne prečice",
            "Dole povezujete audio uređaje i dodeljujete globalne prečice na tastaturi.",
        ),
    ],
};

static ONBOARDING_SL: OnboardingCopy = OnboardingCopy {
    title: "Začetna nastavitev DisplayDecka",
    step_prefix: "Korak",
    welcome_heading: "Izberite jezik",
    welcome_desc: "Izberite jezik vmesnika in menija v sistemski vrstici.",
    appearance_heading: "Prilagodite videz",
    appearance_desc: "Izberite temo, barvo poudarka in velikost pisave.",
    startup_heading: "Zagon z Windows",
    startup_desc: "Nastavite samodejni zagon, visoko prioriteto in obnovitev zvoka profila.",
    ready_heading: "Vse je pripravljeno",
    ready_desc: "Zaženite voden ogled vmesnika ali začnite takoj.",
    back_btn: "Nazaj",
    next_btn: "Naprej",
    start_tour_btn: "Zaženi vodnik",
    skip_tour_btn: "Začni brez vodnika",
    tour_prev_btn: "Prejšnji",
    tour_next_btn: "Naprej",
    tour_finish_btn: "Zaključi vodnik",
    tour_steps: [
        (
            "1. Profili in stanje v živo",
            "Levo vidite trenutno stanje zaslonov in vse shranjene profile.",
        ),
        (
            "2. Zgornja vrstica dejanj",
            "Zgoraj desno shranite nov profil, izklopite zaslone ali odprete Nastavitve.",
        ),
        (
            "3. Nadzor profila",
            "Tu zgoraj uporabite izbrani profil ali zajamete trenutno postavitev Windows.",
        ),
        (
            "4. Interaktivni 2D oder",
            "Povlecite zaslone za poravnavo v Windows ali dvokliknite izklopljen zaslon.",
        ),
        (
            "5. Inšpektor zaslona",
            "Prilagodite ločljivost, osveževanje (Hz), usmerjenost, merilo DPI ali glavni zaslon.",
        ),
        (
            "6. Zvok in globalne bližnjice",
            "Spodaj povežete zvočne naprave in dodelite globalne bližnjice.",
        ),
    ],
};

static ONBOARDING_CA: OnboardingCopy = OnboardingCopy {
    title: "Configuració inicial de DisplayDeck",
    step_prefix: "Pas",
    welcome_heading: "Tria el teu idioma",
    welcome_desc: "Selecciona l'idioma de la interfície i del menú de la safata del sistema.",
    appearance_heading: "Personalitza l'aparença",
    appearance_desc: "Tria el tema, el color d'accent i la mida del text per llegir còmodament.",
    startup_heading: "Inici amb Windows",
    startup_desc: "Configura l'arrencada automàtica, la prioritat alta i la restauració d'àudio.",
    ready_heading: "Tot a punt",
    ready_desc: "Fes una visita guiada que destaca cada zona de la interfície o comença directament.",
    back_btn: "Enrere",
    next_btn: "Següent",
    start_tour_btn: "Inicia la visita",
    skip_tour_btn: "Comença sense visita",
    tour_prev_btn: "Anterior",
    tour_next_btn: "Següent",
    tour_finish_btn: "Finalitza",
    tour_steps: [
        (
            "1. Perfils i estat en directe",
            "A l'esquerra veus l'estat actual de les pantalles i tots els perfils desats.",
        ),
        (
            "2. Barra superior d'accions",
            "A dalt a la dreta pots desar un perfil, apagar monitors o obrir Configuració.",
        ),
        (
            "3. Controls del perfil",
            "Aquí dalt apliques el perfil seleccionat o captures la disposició actual de Windows.",
        ),
        (
            "4. Escenari visual 2D",
            "Arrossega els monitors per alinear-ne la posició a Windows o fes doble clic en una pantalla apagada.",
        ),
        (
            "5. Inspector de pantalla",
            "Ajusta resolució, freqüència (Hz), orientació, escala DPI o marca-la com a principal.",
        ),
        (
            "6. Àudio i dreceres globals",
            "A sota vincules els dispositius d'àudio i assignes dreceres de teclat globals.",
        ),
    ],
};

static ONBOARDING_LT: OnboardingCopy = OnboardingCopy {
    title: "Pradinė DisplayDeck sąranka",
    step_prefix: "Žingsnis",
    welcome_heading: "Pasirinkite kalbą",
    welcome_desc: "Pasirinkite sąsajos ir sistemos dėklo meniu kalbą.",
    appearance_heading: "Pritaikykite išvaizdą",
    appearance_desc: "Pasirinkite temą, akcento spalvą ir šrifto dydį patogiam skaitymui.",
    startup_heading: "Paleidimas su Windows",
    startup_desc: "Nustatykite automatinį paleidimą, aukštą prioritetą ir garso atkūrimą.",
    ready_heading: "Viskas paruošta",
    ready_desc: "Peržiūrėkite interaktyvų gidą arba pradėkite naudotis iš karto.",
    back_btn: "Atgal",
    next_btn: "Toliau",
    start_tour_btn: "Pradėti gidą",
    skip_tour_btn: "Pradėti be gido",
    tour_prev_btn: "Ankstesnis",
    tour_next_btn: "Toliau",
    tour_finish_btn: "Baigti gidą",
    tour_steps: [
        (
            "1. Profiliai ir tiesioginė būsena",
            "Kairėje matote dabartinę ekranų būseną ir visus išsaugotus profilius.",
        ),
        (
            "2. Viršutinė veiksmų juosta",
            "Viršuje dešinėje išsaugote profilį, išjungiate monitorius arba atidarote Nustatymus.",
        ),
        (
            "3. Profilio valdikliai",
            "Čia viršuje pritaikote pasirinktą profilį arba užfiksuojate dabartinį Windows išdėstymą.",
        ),
        (
            "4. Interaktyvi 2D scena",
            "Vilkite monitorius koordinatėms suderinti arba dukart spustelėkite išjungtą ekraną.",
        ),
        (
            "5. Ekrano inspektorius",
            "Keiskite raišką, dažnį (Hz), orientaciją, DPI mastelį arba pagrindinį ekraną.",
        ),
        (
            "6. Garsas ir spartieji klavišai",
            "Apačioje priskiriate garso išvestis ir globalius sparčiuosius klavišus.",
        ),
    ],
};

static ONBOARDING_LV: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Sākotnējā iestatīšana",
    step_prefix: "Solis",
    welcome_heading: "Izvēlieties valodu",
    welcome_desc: "Izvēlieties saskarnes un sistēmas teknes izvēlnes valodu.",
    appearance_heading: "Pielāgojiet izskatu",
    appearance_desc: "Izvēlieties motīvu, akcenta krāsu un fonta izmēru ērtai lasīšanai.",
    startup_heading: "Startēšana ar Windows",
    startup_desc: "Iestatiet automātisku palaišanu, augstu prioritāti un profila audio atjaunošanu.",
    ready_heading: "Viss ir gatavs",
    ready_desc: "Apskatiet interaktīvo ceļvedi vai sāciet darbu uzreiz.",
    back_btn: "Atpakaļ",
    next_btn: "Tālāk",
    start_tour_btn: "Sākt ceļvedi",
    skip_tour_btn: "Sākt bez ceļveža",
    tour_prev_btn: "Iepriekšējais",
    tour_next_btn: "Tālāk",
    tour_finish_btn: "Pabeigt ceļvedi",
    tour_steps: [
        (
            "1. Profili un tiešraides stāvoklis",
            "Kreisajā pusē redzat pašreizējo ekrānu stāvokli un visus saglabātos profilus.",
        ),
        (
            "2. Augšējā darbību josla",
            "Augšā pa labi saglabājat profilu, izslēdzat monitorus vai atverat Iestatījumus.",
        ),
        (
            "3. Profila vadīklas",
            "Šeit augšā lietojat izvēlēto profilu vai tverat pašreizējo Windows izkārtojumu.",
        ),
        (
            "4. Interaktīvā 2D skatuve",
            "Velciet monitorus, lai saskaņotu Windows koordinātas, vai veiciet dubultklikšķi uz izslēgta ekrāna.",
        ),
        (
            "5. Ekrāna inspektors",
            "Pielāgojiet izšķirtspēju, frekvenci (Hz), orientāciju, DPI mērogu vai galveno ekrānu.",
        ),
        (
            "6. Audio un globālie īsinājumtaustiņi",
            "Apakšā piesaistāt audio ierīces un piešķirat globālus īsinājumtaustiņus.",
        ),
    ],
};

static ONBOARDING_ET: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck Algseadistus",
    step_prefix: "Samm",
    welcome_heading: "Vali keel",
    welcome_desc: "Vali liidese ja süsteemisalve menüü keel.",
    appearance_heading: "Kohanda välimust",
    appearance_desc: "Vali teema, rõhuvärv ja fondi suurus mugavaks lugemiseks.",
    startup_heading: "Käivitamine Windowsiga",
    startup_desc: "Määra automaatne käivitus, kõrge prioriteet ja profiili heli taastamine.",
    ready_heading: "Kõik on valmis",
    ready_desc: "Tee juhendatud ringkäik läbi liidese või alusta kohe.",
    back_btn: "Tagasi",
    next_btn: "Edasi",
    start_tour_btn: "Alusta ringkäiku",
    skip_tour_btn: "Alusta ilma ringkäiguta",
    tour_prev_btn: "Eelmine",
    tour_next_btn: "Järgmine",
    tour_finish_btn: "Lõpeta ringkäik",
    tour_steps: [
        (
            "1. Profiilid ja reaalajas olek",
            "Vasakul näed ekraanide hetkeolekut ja kõiki salvestatud profiile.",
        ),
        (
            "2. Ülemine toiminguriba",
            "Ülal paremal salvestad uue profiili, lülitad monitorid välja või avad Seaded.",
        ),
        (
            "3. Profiili juhtnupud",
            "Siin üleval rakendad valitud profiili või jäädvustad praeguse Windowsi paigutuse.",
        ),
        (
            "4. Interaktiivne 2D-ala",
            "Lohista monitore Windowsi koordinaatide joondamiseks või topeltklõpsa keelatud ekraanil.",
        ),
        (
            "5. Ekraani inspektor",
            "Muuda lahutusvõimet, värskendussagedust (Hz), suunda, DPI skaalat või põhiekraani.",
        ),
        (
            "6. Heli ja globaalsed kiirklahvid",
            "Allpool seod heliseadmed ja määrad globaalsed kiirklahvid.",
        ),
    ],
};

static ONBOARDING_MS: OnboardingCopy = OnboardingCopy {
    title: "Persediaan Awal DisplayDeck",
    step_prefix: "Langkah",
    welcome_heading: "Pilih bahasa anda",
    welcome_desc: "Pilih bahasa untuk antara muka utama dan menu dulang sistem.",
    appearance_heading: "Sesuaikan penampilan",
    appearance_desc: "Pilih tema, warna aksen dan saiz fon untuk bacaan yang selesa.",
    startup_heading: "Permulaan Windows",
    startup_desc: "Tetapkan mula automatik, keutamaan tinggi dan pemulihan audio profil.",
    ready_heading: "Sedia untuk bermula",
    ready_desc: "Ikuti lawatan berpandu yang menyerlahkan setiap bahagian, atau teruskan.",
    back_btn: "Kembali",
    next_btn: "Seterusnya",
    start_tour_btn: "Mulakan lawatan",
    skip_tour_btn: "Mula tanpa lawatan",
    tour_prev_btn: "Sebelumnya",
    tour_next_btn: "Seterusnya",
    tour_finish_btn: "Tamatkan lawatan",
    tour_steps: [
        (
            "1. Profil dan Keadaan Langsung",
            "Di sebelah kiri anda dapat melihat keadaan paparan semasa dan semua profil yang disimpan.",
        ),
        (
            "2. Bar Tindakan Atas",
            "Di bahagian atas kanan, simpan profil baharu, matikan paparan atau buka Tetapan.",
        ),
        (
            "3. Kawalan Profil dan Susun Atur",
            "Di atas ini anda boleh menggunakan profil yang dipilih atau menangkap susun atur Windows semasa.",
        ),
        (
            "4. Pentas 2D Interaktif",
            "Seret monitor untuk menyelaras kedudukan Windows atau klik dua kali skrin yang dinyahdayakan.",
        ),
        (
            "5. Pemeriksa Paparan",
            "Laraskan resolusi, kadar segar semula (Hz), orientasi, skala DPI atau paparan utama.",
        ),
        (
            "6. Audio dan Kekunci Pintas Global",
            "Di bawah ini anda memautkan peranti audio dan menetapkan kekunci pintas global.",
        ),
    ],
};

static ONBOARDING_TL: OnboardingCopy = OnboardingCopy {
    title: "Paunang Pag-setup ng DisplayDeck",
    step_prefix: "Hakbang",
    welcome_heading: "Piliin ang iyong wika",
    welcome_desc: "Piliin ang wika para sa pangunahing interface at menu sa system tray.",
    appearance_heading: "I-customize ang hitsura",
    appearance_desc: "Piliin ang tema, kulay ng accent, at laki ng font para sa komportableng pagbabasa.",
    startup_heading: "Pag-start ng Windows",
    startup_desc: "Piliin kung mag-a-autostart, gagamit ng mataas na priyoridad, at ibabalik ang audio.",
    ready_heading: "Handa ka nang magsimula",
    ready_desc: "Sumama sa gabay na tour na nagpapakita ng bawat bahagi, o magsimula agad.",
    back_btn: "Bumalik",
    next_btn: "Susunod",
    start_tour_btn: "Simulan ang tour",
    skip_tour_btn: "Magsimula nang walang tour",
    tour_prev_btn: "Nakaraan",
    tour_next_btn: "Susunod",
    tour_finish_btn: "Tapusin ang tour",
    tour_steps: [
        (
            "1. Mga Profile at Live na Estado",
            "Sa kaliwa makikita ang kasalukuyang estado ng mga display at lahat ng naka-save na profile.",
        ),
        (
            "2. Itaas na Action Bar",
            "Sa kanang itaas, i-save ang bagong profile, i-off ang mga monitor, o buksan ang Mga Setting.",
        ),
        (
            "3. Mga Kontrol ng Profile",
            "Dito sa itaas mailalapat ang napiling profile o makukuha ang kasalukuyang layout ng Windows.",
        ),
        (
            "4. Interactive 2D Stage",
            "I-drag ang mga monitor upang itugma sa Windows o i-double click ang naka-off na screen.",
        ),
        (
            "5. Display Inspector",
            "Ayusin ang resolusyon, refresh rate (Hz), oryentasyon, DPI scale, o itakda bilang pangunahin.",
        ),
        (
            "6. Audio at Global Hotkeys",
            "Sa ibaba, ikabit ang mga audio device at magtakda ng mga global keyboard shortcut.",
        ),
    ],
};

static ONBOARDING_ZH_TW: OnboardingCopy = OnboardingCopy {
    title: "DisplayDeck 初始設定",
    step_prefix: "步驟",
    welcome_heading: "選擇語言",
    welcome_desc: "選擇主介面與系統匣選單的顯示語言。",
    appearance_heading: "自訂外觀",
    appearance_desc: "選擇佈景主題、強調色與字體大小，讓閱讀更舒適。",
    startup_heading: "Windows 啟動設定",
    startup_desc: "設定是否開機自動啟動、高優先順序啟動以及自動還原音訊。",
    ready_heading: "一切準備就緒",
    ready_desc: "您可以進行互動式導覽來認識每個區域，或直接開始使用。",
    back_btn: "上一步",
    next_btn: "下一步",
    start_tour_btn: "開始導覽",
    skip_tour_btn: "略過導覽",
    tour_prev_btn: "上一步",
    tour_next_btn: "下一步",
    tour_finish_btn: "完成導覽",
    tour_steps: [
        (
            "1. 設定檔與即時狀態",
            "左側顯示目前的螢幕狀態以及所有已儲存的設定檔。",
        ),
        (
            "2. 頂部動作列",
            "右上角可儲存新設定檔、關閉顯示器或開啟設定視窗。",
        ),
        (
            "3. 設定檔操作",
            "上方可套用選定的設定檔、擷取目前 Windows 配置或切換快速模式。",
        ),
        (
            "4. 2D 互動配置區",
            "拖曳顯示器以對齊 Windows 座標，或連按兩下已停用的螢幕將其啟用。",
        ),
        (
            "5. 顯示器檢查器",
            "調整解析度、更新率 (Hz)、方向、DPI 縮放或設為主顯示器。",
        ),
        (
            "6. 音訊與全域快速鍵",
            "下方可綁定音訊輸出裝置並指派全域鍵盤快速鍵。",
        ),
    ],
};

pub fn onboarding_copy(lang: Language) -> &'static OnboardingCopy {
    match lang {
        Language::Es => &ONBOARDING_ES,
        Language::En => &ONBOARDING_EN,
        Language::Pt => &ONBOARDING_PT,
        Language::Fr => &ONBOARDING_FR,
        Language::De => &ONBOARDING_DE,
        Language::It => &ONBOARDING_IT,
        Language::Nl => &ONBOARDING_NL,
        Language::Pl => &ONBOARDING_PL,
        Language::Ru => &ONBOARDING_RU,
        Language::Uk => &ONBOARDING_UK,
        Language::Tr => &ONBOARDING_TR,
        Language::Sv => &ONBOARDING_SV,
        Language::Id => &ONBOARDING_ID,
        Language::Ja => &ONBOARDING_JA,
        Language::Zh => &ONBOARDING_ZH,
        Language::Ko => &ONBOARDING_KO,
        Language::Cs => &ONBOARDING_CS,
        Language::Ro => &ONBOARDING_RO,
        Language::Hu => &ONBOARDING_HU,
        Language::El => &ONBOARDING_EL,
        Language::Vi => &ONBOARDING_VI,
        Language::Nb => &ONBOARDING_NB,
        Language::Da => &ONBOARDING_DA,
        Language::Fi => &ONBOARDING_FI,
        Language::Sk => &ONBOARDING_SK,
        Language::Hr => &ONBOARDING_HR,
        Language::Bg => &ONBOARDING_BG,
        Language::Sr => &ONBOARDING_SR,
        Language::Sl => &ONBOARDING_SL,
        Language::Ca => &ONBOARDING_CA,
        Language::Lt => &ONBOARDING_LT,
        Language::Lv => &ONBOARDING_LV,
        Language::Et => &ONBOARDING_ET,
        Language::Ms => &ONBOARDING_MS,
        Language::Tl => &ONBOARDING_TL,
        Language::ZhTw => &ONBOARDING_ZH_TW,
    }
}
