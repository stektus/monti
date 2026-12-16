// Русский. Ключ — английский оригинал; нет перевода — виден оригинал.
// Названия сервисов (Google Drive, Nextcloud, MinIO), протоколы и образцы
// путей не переводятся намеренно: человек ищет их ровно в том виде, в каком
// они написаны у провайдера.
export default {
  // ---------- блоки с разметкой внутри ----------
  "install.intro": `Monti работает через свободный движок
    <a href="https://rclone.org" target="_blank" rel="noreferrer">rclone</a>,
    он и разговаривает с облачными сервисами. Пока он не установлен — нажмите
    кнопку ниже, и Monti загрузит его сам (права администратора не нужны).`,
  "drives.empty.hint": `Нажмите <b>Добавить облако</b>, войдите в браузере — и
    ваши файлы появятся обычной папкой на этом компьютере.`,
  "about.license": `Свободная программа, лицензия MIT. Работает на
    <a href="https://rclone.org" target="_blank" rel="noreferrer">rclone</a>.`,
  "key.step.project": `<a href="https://console.cloud.google.com/projectcreate" class="ext">Создайте проект</a> в Google Cloud (название любое).`,
  "key.step.api": `<a href="https://console.cloud.google.com/apis/library/drive.googleapis.com" class="ext">Включите для него Google Drive API</a>.`,
  "key.step.consent": `<a href="https://console.cloud.google.com/auth/branding" class="ext">Настройте экран согласия</a>: выберите External, затем заполните страницу <b>Branding</b> — имя приложения, свою почту и все три ссылки в блоке <b>App domain</b>. Пока их нет, следующий шаг остаётся недоступным. Можно взять страницы самой Monti, они описывают это же приложение: <b>stektus.github.io/monti/</b> домашней страницей, <b>…/privacy.html</b>, <b>…/terms.html</b>, а в <b>Authorized domains</b> добавить <b>stektus.github.io</b>. Логотип не загружайте — из-за него приложение уйдёт на проверку Google.`,
  "key.step.publish": `<b><a href="https://console.cloud.google.com/auth/audience" class="ext">Опубликуйте приложение</a></b> (Audience → Publish app → подтвердите, чтобы статус стал «In production»). <b>Не пропускайте этот шаг.</b> Пока стоит «Testing», Google не пустит вас без списка тестовых пользователей, а каждый удавшийся вход <b>перестаёт действовать ровно через семь дней</b> — диск будет отваливаться раз в неделю.`,
  "key.step.credentials": `<a href="https://console.cloud.google.com/apis/credentials" class="ext">Создайте учётные данные</a> → OAuth client ID → тип «Desktop app».`,
  "key.unverified": `При входе Google предупредит «Google hasn’t verified this
    app» — для собственного ключа это нормально: нажмите
    <b>Advanced&nbsp;→ Go&nbsp;to&nbsp;… (unsafe)</b> и продолжите.`,
  "sync.watch.note": `Monti следит за этой папкой и запускает синхронизацию
    через несколько секунд после того, как вы что-то в ней измените.
    Изменения, сделанные в облаке, находит проверка раз в 15 минут —
    следить можно только за этим компьютером.`,
  "sync.conflict.kept": `Вторая версия никогда не удаляется: она остаётся рядом
    с победившей, с <code>.conflict</code> в имени, и Monti спросит, что с ней
    делать.`,
  "report.note": `Версии, рабочий стол под приложением, ваши диски и хвосты
    обоих журналов — одним куском. Прочитайте и вставьте в отчёт об ошибке.
    Токены и пароли из него вырезаны, домашний каталог записан как
    <code>~</code>.`,

  // ---------- шапка ----------
  "Mount your clouds": "Облака как обычные папки",
  Drives: "Диски",
  Sync: "Синхронизация",
  Settings: "Настройки",
  "Restart engine": "Перезапустить движок",
  "starting…": "запускается…",
  "The engine stopped — restart it and remount your drives":
    "Движок остановился — перезапустите его и подключите диски заново",
  "Transferring data to/from the cloud": "Обмен данными с облаком",
  "Engine status": "Состояние движка",

  // ---------- диски ----------
  "One more step": "Остался один шаг",
  "Download engine": "Загрузить движок",
  "Your drives": "Ваши диски",
  "{name} is connected": "{name} подключён",
  "{name} is disconnected": "{name} отключён",
  "Sync of {name} started": "Синхронизация {name} начата",
  "Sync of {name} finished": "Синхронизация {name} завершена",
  "Add cloud": "Добавить облако",
  "No clouds connected yet": "Ни одного облака ещё не подключено",

  // ---------- синхронизация ----------
  "Synced folders": "Синхронизируемые папки",
  "Nothing is being synced": "Ничего не синхронизируется",
  "A synced folder is a real copy on this computer, kept the same as a folder in the cloud in both directions. Unlike a mounted drive it works with no network — and catches up afterwards. Syncing happens while Monti is running.":
    "Синхронизируемая папка — это настоящая копия на этом компьютере, которую Monti держит одинаковой с папкой в облаке в обе стороны. В отличие от подключённого диска она работает без сети, а изменения догоняют потом. Синхронизация идёт, пока запущен Monti.",

  // ---------- настройки: общие ----------
  General: "Общие",
  Appearance: "Внешний вид",
  "Follows your desktop unless you pick one here.":
    "Наследуется от системы, пока вы не выберете что-то здесь.",
  "Match system": "Как в системе",
  Light: "Светлая",
  Dark: "Тёмная",
  Language: "Язык",
  "Follows your desktop unless you pick one here. Messages coming from the engine stay in English.":
    "Наследуется от системы, пока вы не выберете что-то здесь. Сообщения от движка остаются английскими.",
  "Start Monti on login": "Запускать Monti при входе в систему",
  "Starts in the background: your drives are ready as soon as you sign in, without a window in the way.":
    "Запускается в фоне: диски готовы сразу после входа, и окно не мешает.",
  "Keep drives mounted after quitting": "Оставлять диски подключёнными после выхода",
  "The engine stays in the background so your folders keep working; Monti picks it up again on next start.":
    "Движок остаётся в фоне, и папки продолжают работать; при следующем запуске Monti снова его подхватит.",
  "Keep running in the tray": "Оставаться в трее",
  "Closing the window keeps drives mounted; quit from the tray icon.":
    "Закрытие окна не отключает диски; выйти можно через значок в трее.",
  "Desktop notifications": "Уведомления",
  "Only when something needs you: the engine stops, or the disk is nearly full.":
    "Только когда нужно ваше внимание: движок остановился или диск почти заполнен.",
  "Drives in the file manager": "Диски в файловом менеджере",
  "File managers list a drive by themselves when it is mounted inside your home folder. For a drive mounted anywhere else, Monti adds it to their sidebar while it is connected.":
    "Диск, подключённый внутри домашней папки, файловые менеджеры показывают сами. Диск, подключённый в другом месте, Monti добавляет на их боковую панель, пока он подключён.",
  "Hardware acceleration": "Аппаратное ускорение",
  "Smoother scrolling. Turn it off if the window comes up blank or draws strangely. Applies when Monti starts again.":
    "Плавная прокрутка. Выключите, если окно открывается пустым или рисуется неправильно. Применится при следующем запуске Monti.",
  "Monti turned this off here: the accelerated renderer failed and the window would have stayed blank. Turning it back on tries again.":
    "Monti выключил ускорение на этом компьютере: оно не заработало, и окно осталось бы пустым. Включите снова, чтобы попробовать ещё раз.",
  "Applies when Monti starts again.": "Применится при следующем запуске Monti.",

  // ---------- настройки: передача ----------
  Transfers: "Передача",
  "Speed limit": "Ограничение скорости",
  "Caps how fast Monti uploads and downloads, so a big transfer doesn't take the whole connection. Applies immediately.":
    "Ограничивает скорость отправки и загрузки, чтобы большая передача не забирала весь канал. Действует сразу.",
  "No limit": "Без ограничений",
  "256 kB/s": "256 кБ/с",
  "1 MB/s": "1 МБ/с",
  "5 MB/s": "5 МБ/с",
  "10 MB/s": "10 МБ/с",
  "25 MB/s": "25 МБ/с",
  "Recent transfers": "Недавние передачи",
  "What the engine has moved since it started. The list is kept by the engine, so it empties whenever the engine restarts.":
    "Что движок передал с момента запуска. Список ведёт сам движок, поэтому после его перезапуска список пуст.",

  // ---------- настройки: хранилище ----------
  Storage: "Хранилище",
  "Cached by your drives": "В кэше дисков",
  "Free on this disk": "Свободно на этом диске",
  "Limit per drive by default": "Ограничение на диск по умолчанию",
  "Opening a file downloads a copy here so apps can work with it. Each drive drops its oldest copies once it reaches the limit, which you can change per drive in its settings.":
    "Когда вы открываете файл, его копия загружается сюда, чтобы программы могли с ним работать. Дойдя до предела, диск удаляет самые старые копии; для каждого диска предел меняется в его настройках.",

  // ---------- настройки: о программе ----------
  About: "О программе",
  Engine: "Движок",
  "Engine path": "Путь к движку",
  "Connections file": "Файл подключений",
  "Open config folder": "Открыть папку настроек",
  "Reinstall engine": "Переустановить движок",
  "Re-download the rclone engine — fixes a corrupted or outdated download":
    "Загрузить rclone заново — лечит повреждённый или устаревший файл",

  // ---------- добавление облака ----------
  "Add a cloud": "Добавить облако",
  Provider: "Сервис",
  "WebDAV / Nextcloud": "WebDAV / Nextcloud",
  "S3-compatible storage": "Хранилище, совместимое с S3",
  "Encrypted folder": "Зашифрованная папка",
  Name: "Название",
  "(the folder will be called this)": "(так будет называться папка)",
  "e.g. gdrive": "напр. gdrive",
  "Server URL": "Адрес сервера",
  "Server type": "Тип сервера",
  "Other WebDAV server": "Другой сервер WebDAV",
  Username: "Пользователь",
  Password: "Пароль",
  Service: "Служба",
  "Other S3-compatible": "Другое, совместимое с S3",
  "Access key ID": "Идентификатор ключа доступа",
  "Secret access key": "Секретный ключ доступа",
  Endpoint: "Точка доступа",
  Region: "Регион",
  "e.g. eu-central-1": "напр. eu-central-1",
  "(optional)": "(необязательно)",
  Host: "Сервер",
  Port: "Порт",
  "SSH key file": "Файл ключа SSH",
  "(instead of password)": "(вместо пароля)",
  "Files are encrypted on this computer before they leave it, so the provider stores gibberish — file contents and names alike. You use the encrypted drive like any other: mount it, or sync a folder with it.":
    "Файлы шифруются на этом компьютере, прежде чем его покинуть, поэтому сервис хранит нечитаемое — и содержимое, и имена. Пользоваться зашифрованным диском можно как любым другим: подключить или синхронизировать с ним папку.",
  "Drive to store it on": "Диск, на котором хранить",
  "Folder there": "Папка на нём",
  "Repeat password": "Повторите пароль",
  "There is no way to recover this password. Lose it and the files stay encrypted forever — nobody, including you, can read them.":
    "Восстановить этот пароль невозможно. Потеряете — файлы останутся зашифрованными навсегда, и никто, включая вас, их не прочитает.",
  "The password is kept in rclone's config file on this computer, scrambled but not protected: anyone who can read that file can recover it. What encryption protects is the copy in the cloud.":
    "Пароль хранится в файле настроек rclone на этом компьютере — запутанным, но не защищённым: кто прочитает этот файл, тот его восстановит. Шифрование защищает копию, которая лежит в облаке.",
  "I have written the password down somewhere safe":
    "Я записал пароль в надёжном месте",
  "Use my own API key": "Использовать свой ключ API",
  "recommended for Google Drive": "рекомендуется для Google Drive",
  optional: "по желанию",
  "Monti signs you in with the key rclone ships, and every rclone user shares it. A key of your own is worth the trouble when {service} starts refusing or slowing down transfers.":
    "Monti входит общим ключом, который поставляется с rclone и которым пользуются все. Свой ключ стоит заводить тогда, когда {service} начинает отказывать или замедлять передачу.",
  "How to get your own key for {service}": "Как завести свой ключ для {service}",
  "Google is retiring the shared key all rclone apps use — your own free key avoids that and removes speed limits. Takes ~5 minutes, one time:":
    "Google сворачивает общий ключ, которым пользуются все программы на rclone; свой бесплатный ключ избавляет от этого и снимает ограничения скорости. Около 5 минут, один раз:",
  "Copy the Client ID and Client secret below.":
    "Скопируйте Client ID и Client secret в поля ниже.",
  "Your browser will open — sign in and allow access. Monti never sees your password; the access token is stored locally by rclone.":
    "Откроется браузер — войдите и разрешите доступ. Monti не видит вашего пароля; токен доступа rclone хранит локально.",
  "⏳ Waiting for you to authorize in the browser… Press Cancel to abort.":
    "⏳ Ждём подтверждения в браузере… Нажмите «Отмена», чтобы прервать.",
  Cancel: "Отмена",
  Connect: "Подключить",

  "b2.where": `Оба значения берутся со страницы
    <a href="https://secure.backblaze.com/app_keys.htm" class="ext">Application Keys</a>
    в вашей учётной записи Backblaze: создайте ключ и скопируйте две величины,
    которые он покажет один раз. Ключ, созданный для одного ведра, видит
    только его.`,
  "Key ID": "Идентификатор ключа",
  "Application key": "Ключ приложения",
  "Key ID and Application key are required.":
    "Нужны идентификатор ключа и ключ приложения.",

  "jotta.token": `Создаётся на странице безопасности вашей учётной записи —
    <a href="https://www.jottacloud.com/web/secure" class="ext">jottacloud.com → Security</a>
    → Generate personal login token. Он используется один раз, чтобы впустить
    этот компьютер; дальше Jottacloud держит Monti в системе сам.`,
  "Personal login token": "Персональный токен входа",
  "A personal login token is required.": "Нужен персональный токен входа.",

  "storj.where": `Оба берутся в
    <a href="https://storj.io/login" class="ext">консоли Storj</a>. Грант
    доступа — короче: он уже содержит парольную фразу шифрования, ту самую,
    которой зашифрованы файлы и без которой их не прочитать.`,
  "The console does not hand you this one — you chose it there yourself, and it is what the console asks for before it will show your files. Storj never receives it, because files are encrypted on this computer: nobody can look it up or reset it, so written down somewhere safe it is the only copy that matters. Nor is it checked when you connect — another phrase is accepted just as readily and opens an empty drive, because the file names are encrypted too.":
    "Эту фразу консоль не выдаёт — вы сами её там придумали, и именно её консоль спрашивает, прежде чем показать ваши файлы. Storj её никогда не получает, потому что файлы шифруются на этом компьютере: подсмотреть или сбросить её негде, поэтому записанная в надёжном месте она — единственное, что важно. И при входе её никто не проверяет: другая фраза подойдёт так же легко и откроет пустой диск, потому что имена файлов тоже зашифрованы.",
  "Sign-in method": "Способ входа",
  "Access grant": "Грант доступа",
  "Satellite, API key and passphrase": "Сателлит, ключ API и парольная фраза",
  Satellite: "Сателлит",
  "Encryption passphrase": "Парольная фраза шифрования",
  "An access grant is required.": "Нужен грант доступа.",
  "An API key and an encryption passphrase are required.":
    "Нужны ключ API и парольная фраза шифрования.",

  "koofr.password": `Не тот пароль, которым вы входите: Koofr нужен пароль,
    сделанный для приложений, — в
    <a href="https://app.koofr.net/app/admin/preferences/password" class="ext">Настройках → Пароль</a>.
    Учётные записи с двухфакторной аутентификацией работают именно так, а такой
    пароль можно отозвать отдельно.`,
  "Other Koofr-compatible service": "Другой сервис, совместимый с Koofr",
  "API endpoint": "Адрес API",
  "App password": "Пароль для приложения",
  "E-mail and app password are required.": "Нужны почта и пароль для приложения.",
  "An API endpoint is required for other Koofr-compatible services.":
    "Для других сервисов, совместимых с Koofr, нужен адрес API.",

  "mega.password": `Пароль от самой учётной записи, не ключ восстановления.
    Отдельных паролей для приложений у MEGA нет: если на учётной записи
    включена двухфакторная аутентификация, rclone войти не сможет.`,
  "E-mail": "Почта",
  "E-mail and password are required.": "Нужны почта и пароль.",

  "proton.password": `Пароль от учётной записи. Двухпарольный режим Proton,
    где у почтового ящика свой второй пароль, не поддерживается.`,
  "proton.2fa": `Код используется один раз, прямо сейчас, — нажмите
    «Подключить», пока он ещё действителен. Дальше Proton впускает Monti сам.`,
  "Two-factor code": "Код двухфакторной аутентификации",
  "(only if your account asks for one)": "(только если ваша учётная запись его просит)",

  // ---------- настройки диска ----------
  "Drive settings": "Настройки диска",
  "Mount folder": "Папка подключения",
  "Browse…": "Обзор…",
  "~/CloudDrives/…": "~/CloudDrives/…",
  "Leave empty for the default. Applies on next mount.":
    "Пустое поле — папка по умолчанию. Подействует при следующем подключении.",
  "Mount automatically when Monti starts":
    "Подключать автоматически при запуске Monti",
  "Read-only": "Только чтение",
  "(protect files from changes)": "(защитить файлы от изменений)",
  "Cache size limit": "Ограничение кэша",
  "Keep cache for": "Хранить кэш",
  "Opening a file downloads a copy to this computer, so apps can work with it normally. Older copies are dropped once the limit is reached. Applies on next mount.":
    "Когда вы открываете файл, его копия загружается на этот компьютер, чтобы программы работали с ним привычно. Дойдя до предела, Monti удаляет самые старые копии. Подействует при следующем подключении.",
  Folders: "Папки",
  "All folders": "Все папки",
  "Choose…": "Выбрать…",
  "Cached on this computer": "В кэше на этом компьютере",
  "Clear cache": "Очистить кэш",
  unchanged: "без изменений",
  "Sign-in": "Вход",
  "Change…": "Изменить…",
  "Saved on this computer.": "Сохранено на этом компьютере.",
  "Signed in as {who}": "Вход выполнен как {who}",
  "{name} — sign in again": "{name} — войти заново",
  "API key": "Ключ API",
  "Changing the key re-opens the browser to authorize. How to get a key: see “Use my own API key” in the Add cloud dialog.":
    "Смена ключа снова откроет браузер для входа. Как получить ключ — см. «Использовать свой ключ API» в окне добавления облака.",
  "⏳ Waiting for you to authorize in the browser…":
    "⏳ Ждём подтверждения в браузере…",
  "Re-authorize": "Войти заново",
  "Re-run the browser sign-in for this drive":
    "Пройти вход в браузере для этого диска ещё раз",
  Save: "Сохранить",

  // ---------- синхронизация: окно ----------
  "New sync": "Новая синхронизация",
  "Folder on this computer": "Папка на этом компьютере",
  Cloud: "Облако",
  "Folder in the cloud": "Папка в облаке",
  "Leave the cloud folder empty to sync the whole drive — that is rarely what you want.":
    "Пустое поле папки в облаке означает синхронизацию всего диска — так нужно редко.",
  "Only when I press Sync": "Только когда я нажму «Синхронизировать»",
  "As soon as something changes": "Как только что-то изменится",
  "When Monti starts": "При запуске Monti",
  "Every 15 minutes": "Каждые 15 минут",
  "Every hour": "Каждый час",
  "If both sides changed": "Если изменились обе стороны",
  "Keep the newer file": "Оставить более новый файл",
  "Keep the one on this computer": "Оставить тот, что на этом компьютере",
  "Keep the one in the cloud": "Оставить тот, что в облаке",
  "First sync": "Первая синхронизация",
  "When the same file exists on both sides":
    "Когда один и тот же файл есть с обеих сторон",
  "Keep whichever is newer": "Оставлять более новый",
  "This first run is the only one that can overwrite a file with the other side's version. Every run after it compares both sides and keeps conflicts.":
    "Только этот первый запуск может перезаписать файл версией с другой стороны. Каждый следующий сравнивает обе стороны и сохраняет конфликты.",
  Start: "Начать",

  // ---------- небольшие окна ----------
  "Link to this file": "Ссылка на этот файл",
  "Anyone with the link can open the file. Remove the link again in the provider's own web interface.":
    "Файл откроет любой, у кого есть ссылка. Убрать ссылку можно в веб-интерфейсе самого сервиса.",
  Copy: "Копировать",
  Done: "Готово",
  "Choose folders": "Выбрать папки",
  "Select all": "Выбрать все",
  Encrypted: "Зашифровано",
  OK: "ОК",

  // ---------- строки, которые рисует JavaScript ----------

  // ошибки входа
  "Google refused the sign-in (403 access_denied): the Google account you signed in with is not on your app's test-user list.\n\nFix: open console.cloud.google.com/auth/audience → Test users → Add users → add your own e-mail → Save, then try again.":
    "Google отказал во входе (403 access_denied): учётная запись, которой вы вошли, не внесена в список тестовых пользователей вашего приложения.\n\nКак исправить: откройте console.cloud.google.com/auth/audience → Test users → Add users → добавьте свою почту → Save и попробуйте снова.",
  "Google rejected the API key (invalid_client): the Client ID or Client secret has a typo. Copy both values again from console.cloud.google.com/apis/credentials.":
    "Google не принял ключ API (invalid_client): в Client ID или Client secret опечатка. Скопируйте оба значения заново с console.cloud.google.com/apis/credentials.",
  "Another authorization is still waiting in some browser tab (port 53682 is busy). Close old rclone/Google tabs, wait a few seconds and try again.":
    "В какой-то вкладке браузера ещё ждёт предыдущий вход (порт 53682 занят). Закройте старые вкладки rclone/Google, подождите несколько секунд и попробуйте снова.",

  // выбор папок
  "1 folder left out: {folder}": "одна папка исключена: {folder}",
  "{n} folders left out": { one: "{n} папка исключена", few: "{n} папки исключены", many: "{n} папок исключено", other: "{n} папок исключено" },
  "Reading the cloud…": "Читаем облако…",
  "This folder has no subfolders.": "В этой папке нет подпапок.",
  "Folders of \"{name}\"": "Папки диска «{name}»",
  "Unticked folders are left out of the mounted drive: they stay in the cloud, they just do not appear on this computer.":
    "Снятые галочки исключают папки из подключённого диска: в облаке они остаются, просто не появляются на этом компьютере.",
  "Folders to sync": "Папки для синхронизации",
  "Unticked folders are not synced: they stay as they are on both sides, and Monti stops comparing them.":
    "Снятые галочки исключают папки из синхронизации: с обеих сторон они остаются как есть, Monti просто перестаёт их сверять.",
  "Pick the cloud first — its folders are what you choose from.":
    "Сначала выберите облако — папки берутся именно из него.",

  // движок
  "engine not installed": "движок не установлен",
  "engine running": "движок работает",
  "engine failed": "движок не запустился",
  "engine stopped": "движок остановился",
  "restarting…": "перезапускается…",
  "{which} is no longer mounted — something unmounted it outside Monti. Press Mount on the drive to bring the folder back.":
    "{which} больше не подключён — что-то отключило диск вне Monti. Нажмите «Подключить» на диске, чтобы вернуть папку.",
  "Monti: a drive disconnected": "Monti: диск отключён",
  "{which} is no longer mounted. Open Monti and press Mount.":
    "{which} больше не подключён. Откройте Monti и нажмите «Подключить».",
  "The rclone engine stopped unexpectedly — your drives are disconnected. Press “Restart engine” to bring them back.":
    "Движок rclone неожиданно остановился — диски отключены. Нажмите «Перезапустить движок», чтобы вернуть их.",
  "Monti: your drives are disconnected": "Monti: диски отключены",
  "The rclone engine stopped. Open Monti and press “Restart engine”.":
    "Движок rclone остановился. Откройте Monti и нажмите «Перезапустить движок».",
  "The engine isn't running.": "Движок не работает.",

  // квота и активность
  "{used} of {total} used in the cloud": "{used} из {total} занято в облаке",
  "{used} used in the cloud": "{used} занято в облаке",
  "{n} files · {speed}": { one: "{n} файл · {speed}", few: "{n} файла · {speed}", many: "{n} файлов · {speed}", other: "{n} файлов · {speed}" },

  // чипы на карточке диска
  mounted: "подключён",
  "Uploading changes to the cloud": "Отправляем изменения в облако",
  syncing: "синхронизация",
  "Mounted outside Monti (e.g. a systemd service).":
    "Подключён вне Monti (например, службой systemd).",
  "mounted · system": "подключён · система",
  "disconnected": "не подключён",
  "The engine stopped, so this folder is not connected.": "Движок остановлен, поэтому папка сейчас не подключена.",
  "not mounted": "не подключён",
  "mounting…": "подключается…",
  "not answering": "не отвечает",
  "The encrypted copy is stored here": "Здесь хранится зашифрованная копия",
  "Connected through your own API key": "Подключён через свой ключ API",
  "own key": "свой ключ",
  "Signing in with the key rclone shares with every user — Google stops accepting it during 2026":
    "Вход через ключ, общий для всех пользователей rclone — Google перестанет его принимать в течение 2026 года",
  "shared key": "общий ключ",
  "Google is retiring the key rclone signs in with, during 2026. Still using it: {names}. Each drive's ⚙ settings has an API key section that walks through making your own.":
    "Google сворачивает ключ, которым входит rclone, в течение 2026 года. Всё ещё на нём: {names}. В настройках диска (⚙) есть раздел API key, который проведёт через создание своего.",
  "Read-only: files cannot be changed": "Только чтение: файлы нельзя изменять",
  "read-only": "только чтение",
  "in {name}": "в {name}",
  encrypted: "зашифрованный",
  "{size} cached on this computer": "{size} в кэше на этом компьютере",

  // действия с диском
  "Open folder": "Открыть папку",
  Unmount: "Отключить",
  Mount: "Подключить",
  Remove: "Удалить",
  "Uploads are still running": "Отправка ещё идёт",
  "{n} file(s) from \"{name}\" have not reached the cloud yet.":
    { one: "{n} файл с диска «{name}» ещё не добрался до облака.", few: "{n} файла с диска «{name}» ещё не добрались до облака.", many: "{n} файлов с диска «{name}» ещё не добрались до облака.", other: "{n} файлов с диска «{name}» ещё не добрались до облака." },
  "Unmounting pauses the upload; it resumes the next time you mount the drive.":
    "Отключение приостанавливает отправку; она продолжится, когда вы подключите диск снова.",
  "Until then those changes exist only on this computer.":
    "До тех пор эти изменения существуют только на этом компьютере.",
  "Shutting the computer down before the next mount can lose them.":
    "Если выключить компьютер до следующего подключения, их можно потерять.",
  "Unmount anyway": "Всё равно отключить",
  "Unmount \"{name}\"?": "Отключить «{name}»?",
  "This drive was mounted outside Monti — by a systemd service or a manual rclone mount.":
    "Этот диск подключён вне Monti — службой systemd или запуском rclone вручную.",
  "Close any app still using files there first.":
    "Сначала закройте программы, которые ещё работают с файлами оттуда.",
  "A service that manages this mount may bring it back, or may need to be disabled separately.":
    "Служба, которая управляет этим подключением, может вернуть его обратно — тогда её нужно отключить отдельно.",
  "Unsaved changes in files that are still open would be lost.":
    "Несохранённые изменения в открытых файлах будут потеряны.",
  "Files in the cloud are not touched.": "Файлы в облаке остаются нетронутыми.",
  "The saved sign-in for this drive is removed from the rclone config on this machine.":
    "Сохранённый вход для этого диска будет убран из настроек rclone на этой машине.",
  "The empty mount folder {folder} is removed.": "Пустая папка подключения {folder} будет удалена.",
  "Disconnect \"{name}\" from this computer?": "Отключить «{name}» от этого компьютера?",
  "The drive disappears from Monti. You can add it back later by signing in again.":
    "Диск исчезнет из Monti. Позже его можно добавить снова, войдя ещё раз.",
  Disconnect: "Отключить",
  "Also delete {size} of cached file copies": "Также удалить {size} кэшированных копий файлов",
  "Share a file": "Поделиться файлом",
  "Get a link to a file in this drive": "Получить ссылку на файл с этого диска",
  Copied: "Скопировано",
  "Press Ctrl+C": "Нажмите Ctrl+C",
  "Auto-mount of “{name}” failed: {error}":
    "Автоподключение «{name}» не удалось: {error}",
  "“{name}” is not mounted yet — trying again in {wait}s. Right after login this usually means the network is still coming up.":
    "«{name}» ещё не подключён — попробуем снова через {wait} с. Сразу после входа это обычно значит, что сеть ещё поднимается.",

  // расписание синхронизации
  manual: "вручную",
  "as soon as something changes": "как только что-то изменится",
  "when Monti starts": "при запуске Monti",
  "every 15 minutes": "каждые 15 минут",
  "every hour": "каждый час",

  // карточка синхронизации
  ready: "готово",
  "not synced yet": "ещё не синхронизировано",
  "last sync {when}": "последняя синхронизация {when}",
  "last sync failed {when}: {error}":
    "последняя синхронизация не удалась {when}: {error}",
  "never synced": "ни разу не синхронизировано",
  "watching {n} folder(s) for changes": { one: "следим за изменениями в {n} папке", few: "следим за изменениями в {n} папках", many: "следим за изменениями в {n} папках", other: "следим за изменениями в {n} папках" },
  "too many subfolders to watch them all — checked every 15 minutes instead":
    "слишком много вложенных папок, чтобы следить за всеми — проверяем раз в 15 минут",
  "this folder is not on this computer right now": "этой папки сейчас нет на компьютере",
  "this system does not let Monti watch folders — checked every 15 minutes instead":
    "эта система не даёт Monti следить за папками — проверяем раз в 15 минут",
  Stop: "Остановить",
  "Sync now": "Синхронизировать",
  "Settings for this pair": "Настройки этой пары",
  "\"{name}\" has not been synced yet. Monti will compare {local} and {remote} and make them match.":
    "«{name}» ещё не синхронизировалась. Monti сверит {local} и {remote} и сделает их одинаковыми.",
  "Measuring the cloud folder…": "Измеряем папку в облаке…",
  "{n} files": { one: "{n} файле", few: "{n} файлах", many: "{n} файлах", other: "{n} файлах" },
  "The cloud side holds {size} in {files}.": "В облаке — {size} в {files}.",
  "The cloud side holds {size} in {files}; this computer has {free} free.":
    "В облаке — {size} в {files}; на этом компьютере свободно {free}.",
  "It will not all fit — leave some folders out first.":
    "Всё это не поместится — сначала исключите часть папок.",
  "Sync of \"{name}\" could not start: {error}":
    "Синхронизация «{name}» не началась: {error}",
  "Files were deleted": "Файлы были удалены",
  "{n} of {total} file(s) are gone from one side of \"{name}\". Syncing will remove them from the other side too.":
    { one: "{n} из {total} файлов исчез с одной стороны пары «{name}». Синхронизация удалит его и с другой стороны.", few: "{n} из {total} файлов исчезли с одной стороны пары «{name}». Синхронизация удалит их и с другой стороны.", many: "{n} из {total} файлов исчезли с одной стороны пары «{name}». Синхронизация удалит их и с другой стороны.", other: "{n} из {total} файлов исчезли с одной стороны пары «{name}». Синхронизация удалит их и с другой стороны." },
  "Files are gone from one side of \"{name}\". Syncing will remove them from the other side too.":
    "С одной стороны пары «{name}» исчезли файлы. Синхронизация удалит их и с другой стороны.",
  "on this computer: {path}": "на этом компьютере: {path}",
  "in the cloud: {path}": "в облаке: {path}",
  "if this is not what you expected, cancel and check both folders first":
    "если вы такого не ожидали — отмените и сначала проверьте обе папки",
  "Delete them": "Удалить их",
  "Stop asking for this pair": "Больше не спрашивать для этой пары",
  "syncing — {n} file(s), {size}": { one: "синхронизация — {n} файл, {size}", few: "синхронизация — {n} файла, {size}", many: "синхронизация — {n} файлов, {size}", other: "синхронизация — {n} файлов, {size}" },
  "syncing — checking {n} file(s)": { one: "синхронизация — проверяем {n} файл", few: "синхронизация — проверяем {n} файла", many: "синхронизация — проверяем {n} файлов", other: "синхронизация — проверяем {n} файлов" },
  "Sync of \"{name}\" failed: {error}": "Синхронизация «{name}» не удалась: {error}",
  "Monti: sync failed": "Monti: синхронизация не удалась",
  "\"{name}\" did not finish: {error}": "«{name}» не завершилась: {error}",

  // конфликты
  "{n} file(s) changed on both sides": { one: "{n} файл изменён с обеих сторон", few: "{n} файла изменены с обеих сторон", many: "{n} файлов изменены с обеих сторон", other: "{n} файлов изменены с обеих сторон" },
  "no current version — both sides were renamed":
    "текущей версии нет — переименованы обе стороны",
  "Ask before deleting files on the other side":
    "Спрашивать перед удалением файлов на другой стороне",
  "lost track of this run — start it again to be sure":
    "потеряна связь с этим запуском — запустите ещё раз, чтобы быть уверенным",
  "the two sides no longer line up — the next run compares them from scratch":
    "стороны больше не сходятся — следующий запуск сравнит их заново",
  "Could not unmount everything": "Не удалось отключить все диски",
  "keep current": "оставить текущий",
  "Delete this older copy": "Удалить эту более старую копию",
  "keep this": "оставить этот",
  "Put this copy back under the original name": "Вернуть эту копию под исходным именем",
  "keep both": "оставить оба",
  "Rename it to “(copy)” and stop calling it a conflict":
    "Переименовать в «(copy)» и больше не считать конфликтом",

  // окно пары
  "{name} — sync settings": "{name} — настройки синхронизации",
  "Connect a cloud first — there is nothing to sync with.":
    "Сначала подключите облако — синхронизировать пока не с чем.",
  "\"{name}\" will sync from scratch once": "«{name}» один раз синхронизируется с нуля",
  "You changed which folders this pair carries.": "Вы изменили набор папок этой пары.",
  "The next sync compares both sides fully and merges them, keeping the newer copy of anything that differs.":
    "Следующая синхронизация полностью сверит обе стороны и объединит их, оставляя более новую копию всего, что различается.",
  "Nothing is deleted by that run, and folders you left out are simply not touched again.":
    "Тот запуск ничего не удаляет, а исключённые папки просто больше не трогаются.",
  "Stop syncing \"{name}\"?": "Прекратить синхронизацию «{name}»?",
  "Monti forgets this pair. Nothing is deleted:": "Monti забудет эту пару. Ничего не удаляется:",
  "{path} stays exactly as it is": "{path} остаётся как есть",
  "the two simply stop being kept the same": "их просто перестают держать одинаковыми",
  "Stop syncing": "Прекратить синхронизацию",

  // окно настроек диска
  "{name} — settings": "{name} — настройки",
  "Remove this drive": "Удалить этот диск",
  "Monti stops managing it. The files in your cloud are not touched.":
    "Monti перестанет им управлять. Файлы в облаке не трогаются.",
  "unchanged — enter a new one to replace": "без изменений — введите новый, чтобы заменить",
  "Using your own API key.": "Используется свой ключ API.",
  "Using the key rclone shares — Google stops accepting it during 2026, so this drive needs its own before then.":
    "Используется общий ключ rclone — Google перестанет его принимать в течение 2026 года, так что этому диску нужен свой.",
  "Using the key rclone shares with every user, which means sharing the provider's rate limits with them too. Your own key has its own limits.":
    "Используется ключ, общий для всех пользователей rclone, а значит и ограничения провайдера общие с ними. У своего ключа ограничения свои.",
  "{limit} · e.g. 10G": "{limit} · напр. 10G",
  "counting…": "считаем…",
  "nothing cached": "кэш пуст",
  "Unmount the drive first — rclone is using these files right now":
    "Сначала отключите диск — сейчас rclone работает с этими файлами",
  "Delete the downloaded copies kept on this computer":
    "Удалить загруженные копии, лежащие на этом компьютере",
  "Clear the local cache?": "Очистить локальный кэш?",
  "{size} of downloaded copies of \"{name}\" will be deleted from this computer.":
    "{size} загруженных копий диска «{name}» будет удалено с этого компьютера.",
  "They download again the next time you open them.":
    "В следующий раз, когда вы их откроете, они загрузятся снова.",
  "\"{value}\" is not a size — try something like 500M or 10G.":
    "«{value}» — не размер, попробуйте что-то вроде 500M или 10G.",
  "\"{value}\" is not a folder — give a full path, or ~/ to start from home.":
    "«{value}» — это не папка. Укажите полный путь или начните с ~/, чтобы считать от домашнего каталога.",
  "\"{value}\" is not a duration — try something like 30m, 24h or 7d.":
    "«{value}» — не длительность, попробуйте что-то вроде 30m, 24h или 7d.",
  "Enter the Client secret that pairs with the new Client ID.":
    "Введите Client secret, который соответствует новому Client ID.",
  "Enter the Client ID that pairs with this Client secret.":
    "Введите Client ID, который соответствует этому Client secret.",
  "Remount \"{name}\" now?": "Переподключить «{name}» сейчас?",
  "The folders you chose apply from the next mount on.":
    "Выбранный набор папок действует со следующего подключения.",
  "Monti unmounts the drive and mounts it again — a few seconds.":
    "Monti отключит диск и подключит его снова — несколько секунд.",
  "Files open from that folder right now would lose their connection.":
    "Файлы, открытые сейчас из этой папки, потеряют связь.",
  Remount: "Переподключить",

  // хранилище и передачи
  "Only {left} left on this disk. Clear a drive's cache in its settings, or lower its cache size limit.":
    "На этом диске осталось {left}. Очистите кэш диска в его настройках или уменьшите ограничение кэша.",
  "Monti: this disk is nearly full": "Monti: этот диск почти заполнен",
  "Only {left} left. Clear a drive's cache or lower its limit.":
    "Осталось {left}. Очистите кэш диска или уменьшите его ограничение.",
  "Nothing transferred since the engine started.": "С запуска движка ничего не передано.",
  "(unnamed)": "(без имени)",
  failed: "не удалось",
  checked: "проверено",
  "not installed": "не установлен",

  // установка движка
  "Downloading rclone… (10–40 MB)": "Загружаем rclone… (10–40 МБ)",
  "Downloading rclone… {percent}% of {size}": "Загружаем rclone… {percent}% из {size}",
  "Downloading rclone… {size}": "Загружаем rclone… {size}",
  "Done — installed to {path}. Takes effect on the next engine restart.":
    "Готово — установлено в {path}. Подействует после следующего перезапуска движка.",
  "Done!": "Готово!",
  "Tray isn't available on this desktop — closing the window quits Monti. (On Arch/Manjaro: install libayatana-appindicator.)":
    "На этом рабочем столе трея нет — закрытие окна завершает Monti. (На Arch/Manjaro: установите libayatana-appindicator.)",

  // трей
  "{n} drive(s) are still uploading": { one: "{n} диск ещё отправляет файлы", few: "{n} диска ещё отправляют файлы", many: "{n} дисков ещё отправляют файлы", other: "{n} дисков ещё отправляют файлы" },
  "{drives} — open Monti to unmount anyway.":
    "{drives} — откройте Monti, чтобы отключить всё равно.",
  "“{name}” is still uploading": "«{name}» ещё отправляет файлы",
  "{n} file(s) have not reached the cloud yet. Open Monti to unmount anyway.":
    { one: "{n} файл ещё не добрался до облака. Откройте Monti, чтобы отключить всё равно.", few: "{n} файла ещё не добрались до облака. Откройте Monti, чтобы отключить всё равно.", many: "{n} файлов ещё не добрались до облака. Откройте Monti, чтобы отключить всё равно.", other: "{n} файлов ещё не добрались до облака. Откройте Monti, чтобы отключить всё равно." },
  "Could not mount “{name}”": "Не удалось подключить «{name}»",
  "Could not unmount “{name}”": "Не удалось отключить «{name}»",

  // добавление облака
  "⏳ Connecting…": "⏳ Подключаемся…",
  "Server URL is required.": "Нужен адрес сервера.",
  "Access key ID and Secret access key are required.":
    "Нужны Access key ID и Secret access key.",
  "Endpoint is required for non-Amazon S3 services.":
    "Для сервисов S3, отличных от Amazon, нужна точка доступа.",
  "Add a drive first — an encrypted drive lives inside one.":
    "Сначала добавьте диск — зашифрованный диск живёт внутри обычного.",
  "A password is required — that is the whole point.":
    "Нужен пароль — в нём весь смысл.",
  "The two passwords are not the same.": "Пароли не совпадают.",
  "Please confirm the password is written down: it cannot be recovered.":
    "Подтвердите, что пароль записан: восстановить его невозможно.",

  // трей
  "Open Monti": "Открыть Monti",
  Quit: "Выйти",
  "Engine stopped": "Движок остановлен",
  "Engine running": "Движок работает",
  "Engine running · {mounted} of {total} mounted":
    "Движок работает · подключено {mounted} из {total}",
  "Mount “{name}”": "Подключить «{name}»",
  "Unmount “{name}”": "Отключить «{name}»",
  "All {n} drives in Monti…": { one: "Все {n} диск в Monti…", few: "Все {n} диска в Monti…", many: "Все {n} дисков в Monti…", other: "Все {n} дисков в Monti…" },
  "Unmount all {n} drives": { one: "Отключить {n} диск", few: "Отключить все {n} диска", many: "Отключить все {n} дисков", other: "Отключить все {n} дисков" },
  "Monti — engine stopped": "Monti — движок остановлен",
  "Monti — no drives mounted": "Monti — ни один диск не подключён",
  "Monti — {n} drives mounted": { one: "Monti — подключён {n} диск", few: "Monti — подключено {n} диска", many: "Monti — подключено {n} дисков", other: "Monti — подключено {n} дисков" },

    // ---------- зашифрованная конфигурация ----------
  "Your rclone config is locked": "Конфигурация rclone под паролем",
  "unlock.what":
    "Тот пароль, который rclone спрашивает в терминале, а не пароль от " +
    "какого-то из дисков внутри. Хранится в памяти, на диск не пишется.",
  "Config password": "Пароль конфигурации",
  Unlock: "Открыть",
  "The saved password no longer opens this config.":
    "Сохранённый пароль больше не открывает эту конфигурацию.",
  "That is not the password for this config file. It is the one rclone asks for when you run it in a terminal — not a password for any of the drives inside.":
    "Это не пароль от этого файла конфигурации. Нужен тот, который rclone " +
    "спрашивает при запуске в терминале, а не пароль какого-то из дисков внутри.",
  "drives.locked.hint":
    "Диски на месте — rclone не отдаст их, пока не получит пароль, которым " +
    "защищена конфигурация на этом компьютере.",
  "Enter the password": "Ввести пароль",
  "The rclone config is still locked.": "Конфигурация rclone так и не открыта.",
  "The rclone config is locked.": "Конфигурация rclone заперта паролем.",
  "Open Monti and enter the password first.":
    "Откройте Monti и сначала введите пароль.",

  // ---------- пароль на конфигурации rclone ----------
  "Your connections file": "Файл с подключениями",
  "cfglock.note":
    "rclone умеет держать этот файл под паролем — тогда его чтение не даёт " +
    "ничего: ни ваших облаков, ни ключей к ним. Monti спрашивает этот пароль, " +
    "когда файл нужен, держит его в памяти, пока работает, и никуда не " +
    "записывает.",
  "under a password": "под паролем",
  "readable by anything on this computer": "читается всем, что запущено от вас",
  "not created yet": "ещё не создан",
  "cannot tell": "не удалось выяснить",
  "Set a password": "Поставить пароль",
  "Change password": "Сменить пароль",
  "Remove the password": "Снять пароль",
  "Set a config password": "Пароль на конфигурацию",
  "Change the config password": "Смена пароля конфигурации",
  "Remove the config password": "Снятие пароля с конфигурации",
  "Current password": "Текущий пароль",
  "New password": "Новый пароль",
  "Type it again": "Ещё раз",
  "Set the password": "Поставить",
  "Change it": "Сменить",
  "Remove it": "Снять",
  "The two do not match.": "Введённое не совпадает.",
  "That is not the password this config has now.":
    "Это не тот пароль, которым конфигурация защищена сейчас.",
  "Keep it somewhere safe. A config password cannot be recovered — not by Monti, not by rclone, not by your provider: without it this file and every cloud in it are lost.":
    "Сохраните его где-то надёжно. Пароль конфигурации восстановить нельзя — " +
    "ни Monti, ни rclone, ни провайдером: без него этот файл и все облака в " +
    "нём потеряны.",
  "The new password replaces the old one for the whole file. Anything else that opens this config — rclone in a terminal — needs the new one from now on.":
    "Новый пароль заменяет старый для всего файла. Всему, что открывает эту " +
    "конфигурацию — rclone в терминале в том числе, — с этого момента нужен " +
    "новый.",
  "The file goes back to being readable by anything running as you: the names of your clouds and the keys to them.":
    "Файл снова станет читаемым для всего, что запущено от вашего имени: " +
    "имена облаков и ключи к ним.",

  // ---------- единицы ----------
  GB: "ГБ",
  MB: "МБ",
  kB: "кБ",
  "MB/s": "МБ/с",
  "kB/s": "кБ/с",
  "B/s": "Б/с",
  "Problem report": "Отчёт о проблеме",
  "Collect a problem report": "Собрать отчёт о проблеме",
  "Nothing has left this computer. Read it, then paste it wherever you are reporting the problem.":
    "С этого компьютера ничего не ушло. Прочитайте и вставьте туда, где сообщаете о проблеме.",
  "Chosen: {folder}":
    "Выбрано: {folder}",
  "Chosen: the whole drive":
    "Выбран весь диск",
  "The whole drive":
    "Весь диск",
  "Choose a cloud first.":
    "Сначала выберите облако.",
  "Pick the folder to use. Open a folder to see what is inside it.":
    "Выберите папку. Разверните папку, чтобы увидеть, что внутри.",
  "Could not open the link":
    "Не удалось открыть ссылку",
  "Letters, digits, - and _ only.":
    "Только буквы, цифры, - и _.",
  "A drive named \"{name}\" already exists.":
    "Диск с именем «{name}» уже есть.",
  "Use {name}":
    "Взять {name}",
  "Generate a password":
    "Придумать за меня",
  "Hide the password":
    "Скрыть пароль",
  "Show the password":
    "Показать пароль",
  "Found on this computer:":
    "Найдены на этом компьютере:",
  "Which drive?": "Какой диск?",
  "This account has more than one drive. Choose the one you want as a folder on this computer.": "В этой учётной записи несколько дисков. Выберите тот, который станет папкой на этом компьютере.",
  "Use this drive": "Использовать этот диск",
  "error.testingkey": `Google отзывает вход, сделанный ключом со статусом
    <b>Testing</b>, ровно через семь дней — войти заново значит купить себе
    неделю, и только.
    <a href="https://console.cloud.google.com/auth/audience" class="ext">Опубликуйте
    приложение</a> один раз (Audience → Publish app), а затем войдите снова —
    и этот вход будет держаться.`,
  "“{name}”: a Google key that is still in Testing stops working on {date}.":
    "«{name}»: ключ Google со статусом Testing перестанет работать — {date}.",
  "key.testingnote": `Monti не видит статуса вашего приложения, а вы видите:
    если там всё ещё <b>Testing</b>,
    <a href="https://console.cloud.google.com/auth/audience" class="ext">опубликуйте
    приложение</a> (Audience → Publish app) и войдите заново. Тогда вход будет
    держаться.`,
  "“{name}” dropped off — putting it back, next try in {wait}s.":
    "«{name}» отвалился — возвращаю, следующая попытка через {wait} с.",
  "Waiting to upload": "Ждут отправки",
  "Waiting to upload — {name}": "Ждут отправки — {name}",
  "outbox.note": `Сохранены на этом компьютере, но в облако ещё не уехали.
    Monti продолжает попытки сама и после каждой неудачной ждёт дольше —
    пока не вернётся сеть или пока вы не скажете «сейчас».`,
  "Send all now": "Отправить всё сейчас",
  "Send now": "Отправить сейчас",
  "Nothing waiting — everything is in the cloud.": "Ничего не ждёт — всё в облаке.",
  "uploading now": "отправляется",
  "Waiting to upload: {n}": "Ждут отправки: {n}",
  "attempts: {n}": "попыток: {n}",

  // "Mount at login": the drive's own systemd service.
  "Mount at login, without Monti": "Подключать при входе в систему, без Monti",
  "Turn on": "Включить",
  "Turn off": "Выключить",
  "Mounted by the service Monti set up to mount it at login.": "Подключён службой, которую Monti настроила для подключения при входе.",
  "mounted · at login": "подключён · при входе",
  "The service that mounts this drive at login is not running. See: journalctl --user -u {unit}": "Служба, которая подключает этот диск при входе, не работает. Смотрите: journalctl --user -u {unit}",
  "not mounted · service": "не подключён · служба",
  "This drive is mounted by the service Monti set up to mount it at login.": "Этот диск подключён службой, которую Monti настроила для подключения при входе.",
  "The service stays on: the drive comes back at the next login. Turn it off in this drive's settings to stop that.": "Служба остаётся включённой: при следующем входе диск вернётся. Чтобы этого не было, выключите её в настройках диска.",
  "A service called {unit} is already here, and Monti did not write it. Monti will not touch it.": "Служба {unit} уже есть, и её создала не Monti. Monti её не тронет.",
  "On — {unit} mounts this drive at login.": "Включено — {unit} подключает этот диск при входе.",
  "On — {unit} mounts this drive at login, but it is not mounted now.": "Включено — {unit} подключает этот диск при входе, но сейчас он не подключён.",
  "Off — the drive is mounted by Monti, so it needs Monti to be running.": "Выключено — диск подключает Monti, поэтому Monti должна работать.",
  "The service mounts this drive at login — Monti does not need to.": "Этот диск подключает служба при входе — Monti это уже не нужно.",
  "Mount \"{name}\" at login?": "Подключать «{name}» при входе в систему?",
  "Monti writes the systemd service {unit} and starts it now.": "Monti создаст службу systemd {unit} и запустит её сейчас.",
  "The drive is mounted when you log in, whether or not Monti starts.": "Диск подключается при входе в систему, запускается Monti или нет.",
  "If the mount stops, systemd puts it back.": "Если подключение оборвётся, systemd вернёт его.",
  "It uses the same folder, cache limit and hidden folders as Monti does.": "Та же папка, тот же предел кэша и те же скрытые папки, что и у Monti.",
  "Turning this off stops the service and deletes the file.": "Выключение остановит службу и удалит её файл.",
  "The drive is unmounted first and mounted again by the service. Files open from it will be interrupted.": "Сначала диск будет отключён, затем его подключит служба. Открытые с него файлы прервутся.",
  "Something else has this drive mounted already. Unmount it first.": "Этот диск уже подключён чем-то другим. Сначала отключите его.",
  "Unmount this drive first — it is mounted outside Monti.": "Сначала отключите этот диск — он подключён вне Monti.",
  "{name} will be mounted at login": "«{name}» будет подключаться при входе",
  "Stop mounting \"{name}\" at login?": "Перестать подключать «{name}» при входе?",
  "The service {unit} is stopped and its file deleted.": "Служба {unit} будет остановлена, а её файл удалён.",
  "The drive is unmounted now.": "Диск сейчас будет отключён.",
  "Mount it from its card, or tick “Mount automatically” to have Monti do it.": "Подключите его с карточки или отметьте «Подключать автоматически», чтобы это делала Monti.",

  // Carrying a drive to a server: the row, the dialog, the text.
  "Take this drive to another machine": "Перенести этот диск на другую машину",
  "export.row": "Файл службы и команды для сервера или NAS — с той папкой и теми пределами, что выбраны здесь. Никуда ничего не отправляется.",
  "Show…": "Показать…",
  "On another machine": "На другой машине",
  "export.note": "Скопируйте это на ту машину и выполните шаги. Входа здесь нет — шаг 1 говорит, как безопасно перенести и его. Сам текст по-английски: это файл и команды для терминала.",
  "Take \"{name}\" to another machine": "Перенести «{name}» на другую машину",
};
