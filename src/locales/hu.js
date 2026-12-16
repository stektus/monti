// Magyar. A kulcs az angol eredeti; ha nincs fordítás, az eredeti látszik.
// A szolgáltatások neveit (Google Drive, Nextcloud, MinIO), a protokollokat és az
// útvonal-mintákat szándékosan nem fordítjuk: az ember pontosan úgy keresi őket,
// ahogy a szolgáltatónál vannak.
export default {
  // ---------- HTML-jelölést tartalmazó blokkok ----------
  "install.intro": `A Monti a szabad
    <a href="https://rclone.org" target="_blank" rel="noreferrer">rclone</a>
    motort használja a felhőszolgáltatások eléréséhez. Még nincs telepítve — nyomja meg
    az alábbi gombot, és a Monti magától letölti a motort (rendszergazdai jogok
    nem kellenek).`,
  "drives.empty.hint": `Nyomja meg a <b>Felhő hozzáadása</b> gombot, jelentkezzen be a böngészőben — és
    a fájljai közönséges mappaként jelennek meg ezen a számítógépen.`,
  "about.license": `Szabad szoftver, MIT licenc. A
    <a href="https://rclone.org" target="_blank" rel="noreferrer">rclone</a> motoron fut.`,
  "key.step.project": `<a href="https://console.cloud.google.com/projectcreate" class="ext">Hozzon létre egy projektet</a> a Google Cloudban (a név bármi lehet).`,
  "key.step.api": `<a href="https://console.cloud.google.com/apis/library/drive.googleapis.com" class="ext">Engedélyezze hozzá a Google Drive API-t</a>.`,
  "key.step.consent": `<a href="https://console.cloud.google.com/auth/branding" class="ext">Állítsa be a hozzájárulási képernyőt</a>: válassza az External lehetőséget, majd töltse ki a <b>Branding</b> oldalt — az alkalmazás nevét, az e-mail-címét és mind a három hivatkozást az <b>App domain</b> résznél. Amíg ezek hiányoznak, a következő lépés nem elérhető. Használhatja a Monti saját oldalait is, ugyanezt az alkalmazást írják le: <b>stektus.github.io/monti/</b> a kezdőlap, <b>…/privacy.html</b>, <b>…/terms.html</b>, az <b>Authorized domains</b> alá pedig vegye fel a <b>stektus.github.io</b> címet. Logót ne töltsön fel — attól az alkalmazás a Google ellenőrzésére kerül.`,
  "key.step.publish": `<b><a href="https://console.cloud.google.com/auth/audience" class="ext">Tegye közzé az alkalmazást</a></b> (Audience → Publish app → erősítse meg, hogy az állapot „In production” legyen). <b>Ne hagyja ki ezt a lépést.</b> Amíg az alkalmazás „Testing” állapotban van, a Google csak a tesztfelhasználói listán szereplőket engedi be, és minden sikeres engedélyezés <b>pontosan hét nap után lejár</b> — a hozzáférést hét naponta újra engedélyezni kell.`,
  "key.step.credentials": `<a href="https://console.cloud.google.com/apis/credentials" class="ext">Hozzon létre hitelesítő adatokat</a> → OAuth client ID → „Desktop app” típus.`,
  "key.unverified": `Bejelentkezéskor a Google figyelmeztet, hogy „Google hasn’t verified
    this app” — saját kulcs esetén ez normális: nyomja meg a
    <b>Advanced&nbsp;→ Go&nbsp;to&nbsp;… (unsafe)</b> gombot, és folytassa.`,
  "sync.watch.note": `A Monti figyeli ezt a mappát, és néhány másodperccel
    azután indítja a szinkronizálást, hogy Ön módosított benne valamit. A
    felhőben végzett változásokat a 15 percenkénti ellenőrzés találja meg —
    figyelni csak ezt a számítógépet lehet.`,
  "sync.conflict.kept": `A második verzió soha nem tűnik el: ott marad a
    megtartott verzió mellett, <code>.conflict</code> utótaggal a nevében, és a Monti megkérdezi, mit
    tegyen vele.`,
  "report.note": `A verziók, az alkalmazást futtató asztali környezet, a meghajtói és mindkét
    napló vége — egy darabban. Olvassa el, és illessze be a hibajelentésbe.
    A tokeneket és jelszavakat kivágtuk belőle, a saját mappát
    <code>~</code> néven rögzítettük.`,

  // ---------- fejléc ----------
  "Mount your clouds": "Felhőmeghajtók egyszerű mappaként",
  Drives: "Meghajtók",
  Sync: "Szinkronizálás",
  Settings: "Beállítások",
  "Restart engine": "Motor újraindítása",
  "starting…": "indul…",
  "The engine stopped — restart it and remount your drives":
    "A motor leállt — indítsa újra, és csatolja újra a meghajtóit",
  "Transferring data to/from the cloud": "Adatátvitel a felhővel",
  "Engine status": "Motor állapota",

  // ---------- meghajtók ----------
  "One more step": "Már csak egy lépés",
  "Download engine": "Motor letöltése",
  "Your drives": "Az Ön meghajtói",
  "{name} is connected": "{name} csatlakoztatva",
  "{name} is disconnected": "{name} leválasztva",
  "Sync of {name} started": "{name} szinkronizálása elkezdődött",
  "Sync of {name} finished": "{name} szinkronizálása befejeződött",
  "Add cloud": "Felhő hozzáadása",
  "No clouds connected yet": "Még nincs felhő csatlakoztatva",

  // ---------- szinkronizálás ----------
  "Synced folders": "Szinkronizált mappák",
  "Nothing is being synced": "Semmi sem szinkronizálódik",
  "A synced folder is a real copy on this computer, kept the same as a folder in the cloud in both directions. Unlike a mounted drive it works with no network — and catches up afterwards. Syncing happens while Monti is running.":
    "A szinkronizált mappa valódi másolat ezen a számítógépen. A Monti mindkét irányban összhangban tartja a felhőben lévő mappával. A csatolt meghajtóval ellentétben hálózat nélkül is működik — és utólag behozza a lemaradást. A szinkronizálás a Monti futása közben történik.",

  // ---------- beállítások: általános ----------
  General: "Általános",
  Appearance: "Megjelenés",
  "Follows your desktop unless you pick one here.":
    "Az asztali környezet beállítását követi, hacsak itt nem választ mást.",
  "Match system": "Rendszer szerint",
  Light: "Világos",
  Dark: "Sötét",
  Language: "Nyelv",
  "Follows your desktop unless you pick one here. Messages coming from the engine stay in English.":
    "Az asztali környezet beállítását követi, hacsak itt nem választ mást. A motortól érkező üzenetek angolul maradnak.",
  "Start Monti on login": "A Monti indítása bejelentkezéskor",
  "Starts in the background: your drives are ready as soon as you sign in, without a window in the way.":
    "A háttérben indul: a meghajtói már bejelentkezéskor készen állnak, és nem jelenik meg semmilyen ablak.",
  "Keep drives mounted after quitting": "A meghajtók csatolva maradnak kilépés után",
  "The engine stays in the background so your folders keep working; Monti picks it up again on next start.":
    "A motor a háttérben marad, hogy a mappái tovább működjenek; a Monti a következő indításkor újra felveszi vele a kapcsolatot.",
  "Keep running in the tray": "Futás a rendszertálcán",
  "Closing the window keeps drives mounted; quit from the tray icon.":
    "Az ablak bezárásakor a meghajtók csatolva maradnak; a rendszertálca ikonjával léphet ki.",
  "Desktop notifications": "Értesítések",
  "Only when something needs you: the engine stops, or the disk is nearly full.":
    "Csak ha valami az Ön figyelmét igényli: a motor leáll, vagy a lemez majdnem tele van.",
  "Drives in the file manager": "Meghajtók a fájlkezelőben",
  "File managers list a drive by themselves when it is mounted inside your home folder. For a drive mounted anywhere else, Monti adds it to their sidebar while it is connected.":
    "A fájlkezelők maguktól listázzák a meghajtót, ha az a saját mappán belül van csatolva. Ha a meghajtó máshol van csatolva, a Monti hozzáadja az oldalsávjukhoz, amíg csatolva van.",
  "Hardware acceleration": "Hardveres gyorsítás",
  "Smoother scrolling. Turn it off if the window comes up blank or draws strangely. Applies when Monti starts again.":
    "Simább görgetés. Kapcsolja ki, ha az ablak üresen jelenik meg vagy furcsán rajzolódik. A Monti következő indításakor lép életbe.",
  "Monti turned this off here: the accelerated renderer failed and the window would have stayed blank. Turning it back on tries again.":
    "A Monti ezen a gépen kikapcsolta a hardveres gyorsítást: a gyorsított megjelenítő meghibásodott, és az ablak üresen maradt volna. Ha újra bekapcsolja, a Monti ismét megpróbálja.",
  "Applies when Monti starts again.": "A Monti következő indításakor lép életbe.",

  // ---------- beállítások: átvitel ----------
  Transfers: "Átvitel",
  "Speed limit": "Sebességkorlát",
  "Caps how fast Monti uploads and downloads, so a big transfer doesn't take the whole connection. Applies immediately.":
    "Korlátozza a Monti feltöltési és letöltési sebességét, hogy egy nagy átvitel ne foglalja le a teljes kapcsolatot. Azonnal életbe lép.",
  "No limit": "Nincs korlát",
  "256 kB/s": "256 kB/s",
  "1 MB/s": "1 MB/s",
  "5 MB/s": "5 MB/s",
  "10 MB/s": "10 MB/s",
  "25 MB/s": "25 MB/s",
  "Recent transfers": "Legutóbbi adatátvitelek",
  "What the engine has moved since it started. The list is kept by the engine, so it empties whenever the engine restarts.":
    "A motor indulása óta végrehajtott adatátvitelek. A listát a motor tárolja, ezért a motor minden újraindításakor kiürül.",

  // ---------- beállítások: tárhely ----------
  Storage: "Tárhely",
  "Cached by your drives": "A meghajtók gyorsítótárában",
  "Free on this disk": "Szabad hely ezen a lemezen",
  "Limit per drive by default": "Alapértelmezett korlát meghajtónként",
  "Opening a file downloads a copy here so apps can work with it. Each drive drops its oldest copies once it reaches the limit, which you can change per drive in its settings.":
    "Egy fájl megnyitásakor annak másolata ide töltődik le, hogy az alkalmazások dolgozhassanak vele. A korlát elérésekor a Monti törli a legrégebbi másolatokat. A korlátot meghajtónként, az adott meghajtó beállításaiban módosíthatja.",

  // ---------- beállítások: a programról ----------
  About: "Névjegy",
  Engine: "Motor",
  "Engine path": "Motor elérési útja",
  "Connections file": "Kapcsolatok fájlja",
  "Open config folder": "Konfigurációs mappa megnyitása",
  "Reinstall engine": "Motor újratelepítése",
  "Re-download the rclone engine — fixes a corrupted or outdated download":
    "Az rclone motor újraletöltése — javítja a sérült vagy elavult letöltést",

  // ---------- felhő hozzáadása ----------
  "Add a cloud": "Felhő hozzáadása",
  Provider: "Felhőszolgáltató",
  "WebDAV / Nextcloud": "WebDAV / Nextcloud",
  "S3-compatible storage": "S3-kompatibilis tárhely",
  "Encrypted folder": "Titkosított mappa",
  Name: "Név",
  "(the folder will be called this)": "(a mappa neve ez lesz)",
  "e.g. gdrive": "pl. gdrive",
  "Server URL": "Szerver URL",
  "Server type": "Szerver típusa",
  "Other WebDAV server": "Egyéb WebDAV-szerver",
  Username: "Felhasználónév",
  Password: "Jelszó",
  Service: "Szolgáltatás",
  "Other S3-compatible": "Egyéb S3-kompatibilis",
  "Access key ID": "Hozzáférési kulcs azonosítója",
  "Secret access key": "Titkos hozzáférési kulcs",
  Endpoint: "Végpont",
  Region: "Régió",
  "e.g. eu-central-1": "pl. eu-central-1",
  "(optional)": "(nem kötelező)",
  Host: "Gazdagép",
  Port: "Port",
  "SSH key file": "SSH kulcsfájl",
  "(instead of password)": "(jelszó helyett)",
  "Files are encrypted on this computer before they leave it, so the provider stores gibberish — file contents and names alike. You use the encrypted drive like any other: mount it, or sync a folder with it.":
    "A fájlok még azelőtt titkosítódnak ezen a számítógépen, hogy elhagynák azt, így a felhőszolgáltató csak értelmezhetetlen adatokat tárol — a fájlok tartalmát és nevét egyaránt. A titkosított meghajtót ugyanúgy használhatja, mint bármely más meghajtót: csatolhatja, vagy szinkronizálhat vele egy mappát.",
  "Drive to store it on": "Tárolásra szolgáló meghajtó",
  "Folder there": "Mappa rajta",
  "Repeat password": "Jelszó ismétlése",
  "There is no way to recover this password. Lose it and the files stay encrypted forever — nobody, including you, can read them.":
    "Ezt a jelszót semmilyen módon nem lehet visszaállítani. Ha elveszíti, a fájlok örökre titkosítva maradnak — senki sem tudja elolvasni őket, Ön sem.",
  "The password is kept in rclone's config file on this computer, scrambled but not protected: anyone who can read that file can recover it. What encryption protects is the copy in the cloud.":
    "A jelszót az rclone ezen a számítógépen található konfigurációs fájljában tárolja, átalakított, de nem titkosított formában. Aki el tudja olvasni ezt a fájlt, a jelszót is vissza tudja fejteni belőle. A titkosítás csak a felhőben tárolt másolatot védi.",
  "I have written the password down somewhere safe":
    "A jelszót felírtam egy biztonságos helyre",
  "Use my own API key": "Saját API-kulcs használata",
  "recommended for Google Drive": "Google Drive-hoz ajánlott",
  optional: "nem kötelező",
  "Monti signs you in with the key rclone ships, and every rclone user shares it. A key of your own is worth the trouble when {service} starts refusing or slowing down transfers.":
    "A Monti azzal a kulccsal jelentkezik be, amely az rclone-nal érkezik, és amelyen minden rclone-felhasználó osztozik. Saját kulcsot akkor érdemes készíteni, ha a(z) {service} elkezdi megtagadni vagy lassítani az átvitelt.",
  "How to get your own key for {service}": "Hogyan készíthet saját kulcsot a(z) {service} szolgáltatáshoz",
  "Google is retiring the shared key all rclone apps use — your own free key avoids that and removes speed limits. Takes ~5 minutes, one time:":
    "A Google megszünteti a közös kulcsot, amelyet minden rclone-alkalmazás használ — a saját ingyenes kulcs elkerüli ezt, és megszünteti a sebességkorlátokat. Kb. 5 percet vesz igénybe, egyszer:",
  "Copy the Client ID and Client secret below.":
    "Másolja be a Client ID-t és a Client secretet az alábbi mezőkbe.",
  "Your browser will open — sign in and allow access. Monti never sees your password; the access token is stored locally by rclone.":
    "Megnyílik a böngészője — jelentkezzen be, és engedélyezze a hozzáférést. A Monti soha nem látja a jelszavát; a hozzáférési tokent az rclone helyben tárolja.",
  "⏳ Waiting for you to authorize in the browser… Press Cancel to abort.":
    "⏳ Várunk az engedélyezésre a böngészőben… Nyomja meg a „Mégse” gombot a megszakításhoz.",
  Cancel: "Mégse",
  Connect: "Csatlakozás",

  "b2.where": `Mindkét érték a
    <a href="https://secure.backblaze.com/app_keys.htm" class="ext">Application Keys</a>
    oldalról származik a Backblaze-fiókjából: hozzon létre egy kulcsot, és másolja ki a két
    értéket, amelyeket csak egyszer mutat meg. Az adott tárolóhoz készült kulcs
    csak azt a tárolót látja.`,
  "Key ID": "Kulcs azonosítója",
  "Application key": "Alkalmazáskulcs",
  "Key ID and Application key are required.":
    "A kulcsazonosítót és az alkalmazáskulcsot is meg kell adni.",

  "jotta.token": `A fiókja biztonsági oldalán hozható létre —
    <a href="https://www.jottacloud.com/web/secure" class="ext">jottacloud.com → Security</a>
    → Generate personal login token. Egyszer kell használni, hogy beengedje
    ezt a számítógépet; utána a Monti bejelentkezve marad a Jottacloudnál.`,
  "Personal login token": "Személyes bejelentkezési token",
  "A personal login token is required.": "Személyes bejelentkezési token szükséges.",

  "storj.where": `Mindkettő a <a href="https://storj.io/login" class="ext">Storj konzoljában</a> található. A hozzáférési engedély használata egyszerűbb megoldás, mert már tartalmazza a titkosítási jelmondatot: ez titkosítja a fájlokat, és csak ezzel lehet őket újra olvashatóvá tenni.`,
  "The console does not hand you this one — you chose it there yourself, and it is what the console asks for before it will show your files. Storj never receives it, because files are encrypted on this computer: nobody can look it up or reset it, so written down somewhere safe it is the only copy that matters. Nor is it checked when you connect — another phrase is accepted just as readily and opens an empty drive, because the file names are encrypted too.":
    "Ezt a jelmondatot nem a konzol adja meg: Ön választotta ki, és a konzol ezt kéri, mielőtt megmutatná a fájljait. A Storj soha nem kapja meg, mert a fájlok ezen a számítógépen titkosítódnak. Senki sem tudja lekérdezni vagy visszaállítani, ezért fontos, hogy biztonságos helyre felírja: ez az egyetlen példánya. A csatlakozáskor a rendszer nem ellenőrzi a jelmondatot: egy másik jelmondatot is ugyanúgy elfogad, de az egy üres meghajtót nyit meg, mivel a fájlnevek is titkosítva vannak.",
  "Sign-in method": "Bejelentkezési mód",
  "Access grant": "Hozzáférési engedély",
  "Satellite, API key and passphrase": "Satellite, API-kulcs és jelmondat",
  Satellite: "Satellite",
  "Encryption passphrase": "Titkosítási jelmondat",
  "An access grant is required.": "Hozzáférési engedély szükséges.",
  "An API key and an encryption passphrase are required.":
    "API-kulcs és titkosítási jelmondat szükséges.",

  "koofr.password": `Nem az a jelszó, amellyel bejelentkezik: a Koofr
    alkalmazásjelszót kér — a
    <a href="https://app.koofr.net/app/admin/preferences/password" class="ext">Beállítások → Jelszó</a> oldalon.
    A kétfaktoros hitelesítésű fiókok pontosan így működnek, és egy ilyen
    jelszó külön visszavonható.`,
  "Other Koofr-compatible service": "Egyéb Koofr-kompatibilis szolgáltatás",
  "API endpoint": "API-végpont",
  "App password": "Alkalmazásjelszó",
  "E-mail and app password are required.": "E-mail és alkalmazásjelszó szükséges.",
  "An API endpoint is required for other Koofr-compatible services.":
    "Az egyéb Koofr-kompatibilis szolgáltatásokhoz API-végpont szükséges.",

  "mega.password": `A fiók jelszava, nem a helyreállítási kulcs.
    A MEGA nem kínál külön alkalmazásjelszavakat: ha a fiókon
    kétfaktoros hitelesítés van bekapcsolva, az rclone nem tud bejelentkezni.`,
  "E-mail": "E-mail",
  "E-mail and password are required.": "E-mail és jelszó szükséges.",

  "proton.password": `A fiók jelszava. A Proton kétjelszavas módja,
    ahol a postafióknak saját második jelszava van, nem támogatott.`,
  "proton.2fa": `A kód egyszer használatos, és azonnal meg kell adni — nyomja meg
    a „Csatlakozás” gombot, amíg még érvényes. Utána a Proton magától beengedi a Montit.`,
  "Two-factor code": "Kétfaktoros kód",
  "(only if your account asks for one)": "(csak ha a fiókja kéri)",

  // ---------- meghajtó beállításai ----------
  "Drive settings": "Meghajtó beállításai",
  "Mount folder": "Csatolási mappa",
  "Browse…": "Tallózás…",
  "~/CloudDrives/…": "~/CloudDrives/…",
  "Leave empty for the default. Applies on next mount.":
    "Hagyja üresen az alapértelmezéshez. A következő csatoláskor lép életbe.",
  "Mount automatically when Monti starts":
    "Automatikus csatolás a Monti indításakor",
  "Read-only": "Csak olvasható",
  "(protect files from changes)": "(védje a fájlokat a módosításoktól)",
  "Cache size limit": "Gyorsítótár méretkorlátja",
  "Keep cache for": "Gyorsítótár megtartása",
  "Opening a file downloads a copy to this computer, so apps can work with it normally. Older copies are dropped once the limit is reached. Applies on next mount.":
    "Egy fájl megnyitásakor annak másolata töltődik le erre a számítógépre, hogy az alkalmazások szokás szerint dolgozhassanak vele. A korlát elérésekor a Monti eltávolítja a legrégebbi másolatokat. A következő csatoláskor lép életbe.",
  Folders: "Mappák",
  "All folders": "Minden mappa",
  "Choose…": "Választás…",
  "Cached on this computer": "Ezen a számítógépen gyorsítótárazva",
  "Clear cache": "Gyorsítótár törlése",
  unchanged: "változatlan",
  "Sign-in": "Bejelentkezés",
  "Change…": "Módosítás…",
  "Saved on this computer.": "Ezen a számítógépen mentve.",
  "Signed in as {who}": "Bejelentkezve: {who}",
  "{name} — sign in again": "{name} — jelentkezzen be újra",
  "API key": "API-kulcs",
  "Changing the key re-opens the browser to authorize. How to get a key: see “Use my own API key” in the Add cloud dialog.":
    "A kulcs módosításakor a böngésző újra megnyílik a hozzáférés engedélyezéséhez. A kulcs beszerzésének lépéseit a „Felhő hozzáadása” ablak „Saját API-kulcs használata” részében találja.",
  "⏳ Waiting for you to authorize in the browser…":
    "⏳ Várunk az engedélyezésre a böngészőben…",
  "Re-authorize": "Újraengedélyezés",
  "Re-run the browser sign-in for this drive":
    "A böngészős bejelentkezés ismételt elindítása ehhez a meghajtóhoz",
  Save: "Mentés",

  // ---------- szinkronizálás: ablak ----------
  "New sync": "Új szinkronizálás",
  "Folder on this computer": "Mappa ezen a számítógépen",
  Cloud: "Felhő",
  "Folder in the cloud": "Mappa a felhőben",
  "Leave the cloud folder empty to sync the whole drive — that is rarely what you want.":
    "Hagyja üresen a felhőbeli mappát a teljes meghajtó szinkronizálásához — erre ritkán van szükség.",
  "Only when I press Sync": "Csak amikor a Szinkronizálás gombot megnyomom",
  "As soon as something changes": "Amint valami megváltozik",
  "When Monti starts": "A Monti indításakor",
  "Every 15 minutes": "15 percenként",
  "Every hour": "Óránként",
  "If both sides changed": "Ha mindkét oldal megváltozott",
  "Keep the newer file": "Az újabb fájl megtartása",
  "Keep the one on this computer": "Az ezen a számítógépen lévő megtartása",
  "Keep the one in the cloud": "A felhőben lévő megtartása",
  "First sync": "Első szinkronizálás",
  "When the same file exists on both sides":
    "Amikor ugyanaz a fájl mindkét oldalon létezik",
  "Keep whichever is newer": "Az újabb megtartása",
  "This first run is the only one that can overwrite a file with the other side's version. Every run after it compares both sides and keeps conflicts.":
    "Ez az első futtatás az egyetlen, amely felülírhat egy fájlt a másik oldalon található verzióval. A későbbi futtatások összehasonlítják a két oldalt, és megőrzik az ütköző fájlverziókat.",
  Start: "Indítás",

  // ---------- kisebb ablakok ----------
  "Link to this file": "Hivatkozás erre a fájlra",
  "Anyone with the link can open the file. Remove the link again in the provider's own web interface.":
    "A fájlt bárki megnyithatja, aki rendelkezik a hivatkozással. A hivatkozást a felhőszolgáltató saját webes felületén lehet eltávolítani.",
  Copy: "Másolás",
  Done: "Kész",
  "Choose folders": "Mappák kiválasztása",
  "Select all": "Összes kiválasztása",
  Encrypted: "Titkosítva",
  OK: "Rendben",

  // ---------- JavaScript által rajzolt sorok ----------

  // bejelentkezési hibák
  "Google refused the sign-in (403 access_denied): the Google account you signed in with is not on your app's test-user list.\n\nFix: open console.cloud.google.com/auth/audience → Test users → Add users → add your own e-mail → Save, then try again.":
    "A Google elutasította a bejelentkezést (403 access_denied): a bejelentkezéshez használt Google-fiók nincs az alkalmazása tesztfelhasználói listáján.\n\nJavítás: nyissa meg a console.cloud.google.com/auth/audience oldalt → Test users → Add users → adja hozzá a saját e-mail-címét → Save, majd próbálja újra.",
  "Google rejected the API key (invalid_client): the Client ID or Client secret has a typo. Copy both values again from console.cloud.google.com/apis/credentials.":
    "A Google nem fogadta el az API-kulcsot (invalid_client): a Client ID vagy a Client secret el van írva. Másolja ki újra mindkét értéket a console.cloud.google.com/apis/credentials oldalról.",
  "Another authorization is still waiting in some browser tab (port 53682 is busy). Close old rclone/Google tabs, wait a few seconds and try again.":
    "Egy másik engedélyezés még várakozik valamelyik böngészőlapon (az 53682-es port foglalt). Zárja be a régi rclone/Google lapokat, várjon néhány másodpercet, és próbálja újra.",

  // mappaválasztás
  "1 folder left out: {folder}": "1 mappa kihagyva: {folder}",
  "{n} folders left out": { one: "{n} mappa kihagyva", few: "{n} mappa kihagyva", many: "{n} mappa kihagyva", other: "{n} mappa kihagyva" },
  "Reading the cloud…": "Felhő olvasása…",
  "This folder has no subfolders.": "Ennek a mappának nincsenek almappái.",
  "Folders of \"{name}\"": "A(z) „{name}” mappái",
  "Unticked folders are left out of the mounted drive: they stay in the cloud, they just do not appear on this computer.":
    "A kijelöletlen mappák kimaradnak a csatolt meghajtóból: a felhőben megmaradnak, csak nem jelennek meg ezen a számítógépen.",
  "Folders to sync": "Szinkronizálandó mappák",
  "Unticked folders are not synced: they stay as they are on both sides, and Monti stops comparing them.":
    "A kijelöletlen mappák nem szinkronizálódnak: mindkét oldalon úgy maradnak, ahogy vannak, a Monti pedig felhagy az összehasonlításukkal.",
  "Pick the cloud first — its folders are what you choose from.":
    "Először válassza ki a felhőt — a mappákat abból a felhőből választhatja ki.",

  // motor
  "engine not installed": "a motor nincs telepítve",
  "engine running": "a motor fut",
  "engine failed": "a motor nem indult el",
  "engine stopped": "a motor leállt",
  "restarting…": "újraindítás…",
  "{which} is no longer mounted — something unmounted it outside Monti. Press Mount on the drive to bring the folder back.":
    "{which} már nincs csatolva — valami a Montin kívül leválasztotta. A mappa újbóli csatolásához nyomja meg a meghajtón a „Csatolás” gombot.",
  "Monti: a drive disconnected": "Monti: egy meghajtó leválasztva",
  "{which} is no longer mounted. Open Monti and press Mount.":
    "{which} már nincs csatolva. Nyissa meg a Montit, és nyomja meg a „Csatolás” gombot.",
  "The rclone engine stopped unexpectedly — your drives are disconnected. Press “Restart engine” to bring them back.":
    "Az rclone motor váratlanul leállt — a meghajtói le vannak választva. Nyomja meg a „Motor újraindítása” gombot, hogy ismét elérhetők legyenek.",
  "Monti: your drives are disconnected": "Monti: a meghajtói le vannak választva",
  "The rclone engine stopped. Open Monti and press “Restart engine”.":
    "Az rclone motor leállt. Nyissa meg a Montit, és nyomja meg a „Motor újraindítása” gombot.",
  "The engine isn't running.": "A motor nem fut.",

  // kvóta és aktivitás
  "{used} of {total} used in the cloud": "{used} / {total} felhasználva a felhőben",
  "{used} used in the cloud": "{used} felhasználva a felhőben",
  "{n} files · {speed}": { one: "{n} fájl · {speed}", few: "{n} fájl · {speed}", many: "{n} fájl · {speed}", other: "{n} fájl · {speed}" },

  // jelvények a meghajtó kártyáján
  mounted: "csatolva",
  "Uploading changes to the cloud": "Változások feltöltése a felhőbe",
  syncing: "szinkronizálás",
  "Mounted outside Monti (e.g. a systemd service).":
    "A Montin kívül csatolva (pl. systemd szolgáltatás).",
  "mounted · system": "csatolva · rendszer",
  "disconnected": "leválasztva",
  "The engine stopped, so this folder is not connected.": "A motor leállt, ezért ez a mappa jelenleg nincs csatolva.",
  "not mounted": "nincs csatolva",
  "mounting…": "csatolás…",
  "not answering": "nem válaszol",
  "The encrypted copy is stored here": "Itt tárolódik a titkosított másolat",
  "Connected through your own API key": "Saját API-kulccsal csatlakoztatva",
  "own key": "saját kulcs",
  "Signing in with the key rclone shares with every user — Google stops accepting it during 2026":
    "Bejelentkezés az rclone minden felhasználóval közös kulcsával — a Google 2026 folyamán megszünteti az elfogadását",
  "shared key": "közös kulcs",
  "Google is retiring the key rclone signs in with, during 2026. Still using it: {names}. Each drive's ⚙ settings has an API key section that walks through making your own.":
    "A Google 2026 folyamán megszünteti azt a kulcsot, amellyel az rclone bejelentkezik. Még ezt használja: {names}. Minden meghajtó ⚙ beállításaiban van egy API-kulcsokról szóló rész, amely végigvezet a saját kulcs elkészítésén.",
  "Read-only: files cannot be changed": "Csak olvasható: a fájlok nem módosíthatók",
  "read-only": "csak olvasható",
  "in {name}": "a(z) {name} mappában",
  encrypted: "titkosított",
  "{size} cached on this computer": "{size} gyorsítótárazva ezen a számítógépen",

  // meghajtóműveletek
  "Open folder": "Mappa megnyitása",
  Unmount: "Leválasztás",
  Mount: "Csatolás",
  Remove: "Eltávolítás",
  "Uploads are still running": "A feltöltések még folynak",
  "{n} file(s) from \"{name}\" have not reached the cloud yet.":
    { one: "{n} fájl a(z) „{name}” meghajtóról még nem érte el a felhőt.", few: "{n} fájl a(z) „{name}” meghajtóról még nem érte el a felhőt.", many: "{n} fájl a(z) „{name}” meghajtóról még nem érte el a felhőt.", other: "{n} fájl a(z) „{name}” meghajtóról még nem érte el a felhőt." },
  "Unmounting pauses the upload; it resumes the next time you mount the drive.":
    "A leválasztás szünetelteti a feltöltést; a következő csatoláskor folytatódik.",
  "Until then those changes exist only on this computer.":
    "Addig ezek a változások csak ezen a számítógépen léteznek.",
  "Shutting the computer down before the next mount can lose them.":
    "Ha a következő csatolás előtt kikapcsolja a számítógépet, elveszhetnek.",
  "Unmount anyway": "Leválasztás mindenképpen",
  "Unmount \"{name}\"?": "Leválasztja a(z) „{name}” meghajtót?",
  "This drive was mounted outside Monti — by a systemd service or a manual rclone mount.":
    "Ezt a meghajtót a Montin kívül csatolták — systemd szolgáltatással vagy kézi rclone-csatolással.",
  "Close any app still using files there first.":
    "Előbb zárjon be minden alkalmazást, amely még használja az ott található fájlokat.",
  "A service that manages this mount may bring it back, or may need to be disabled separately.":
    "A csatolást kezelő szolgáltatás újracsatolhatja a meghajtót; előfordulhat, hogy magát a szolgáltatást is külön le kell tiltani.",
  "Unsaved changes in files that are still open would be lost.":
    "A még nyitott fájlok nem mentett módosításai elvesznének.",
  "Files in the cloud are not touched.": "A felhőben lévő fájlok érintetlenek maradnak.",
  "The saved sign-in for this drive is removed from the rclone config on this machine.":
    "A meghajtó mentett bejelentkezése törlődik az rclone konfigurációjából ezen a gépen.",
  "The empty mount folder {folder} is removed.": "Az üres {folder} csatolási mappa törlődik.",
  "Disconnect \"{name}\" from this computer?": "Leválasztja a(z) „{name}” meghajtót erről a számítógépről?",
  "The drive disappears from Monti. You can add it back later by signing in again.":
    "A meghajtó többé nem jelenik meg a Montiban. Később újra hozzáadhatja, ha ismét bejelentkezik.",
  Disconnect: "Leválasztás",
  "Also delete {size} of cached file copies": "{size} gyorsítótárazott fájlmásolat törlése is",
  "Share a file": "Fájl megosztása",
  "Get a link to a file in this drive": "Hivatkozás kérése egy fájlhoz ezen a meghajtón",
  Copied: "Másolva",
  "Press Ctrl+C": "Nyomja meg a Ctrl+C kombinációt",
  "Auto-mount of “{name}” failed: {error}":
    "A(z) „{name}” automatikus csatolása nem sikerült: {error}",
  "“{name}” is not mounted yet — trying again in {wait}s. Right after login this usually means the network is still coming up.":
    "A(z) „{name}” még nincs csatolva — újrapróbálkozás {wait} másodperc múlva. Bejelentkezés után ez általában azt jelenti, hogy a hálózati kapcsolat még nem épült fel.",

  // szinkronizálási ütemezés
  manual: "kézi",
  "as soon as something changes": "amint valami megváltozik",
  "when Monti starts": "a Monti indításakor",
  "every 15 minutes": "15 percenként",
  "every hour": "óránként",

  // szinkronizálási kártya
  ready: "kész",
  "not synced yet": "még nincs szinkronizálva",
  "last sync {when}": "utolsó szinkronizálás: {when}",
  "last sync failed {when}: {error}":
    "az utolsó szinkronizálás nem sikerült {when}: {error}",
  "never synced": "soha nem volt szinkronizálva",
  "watching {n} folder(s) for changes": { one: "{n} mappa változásait figyeljük", few: "{n} mappa változásait figyeljük", many: "{n} mappa változásait figyeljük", other: "{n} mappa változásait figyeljük" },
  "too many subfolders to watch them all — checked every 15 minutes instead":
    "túl sok almappa ahhoz, hogy mindet figyeljük — helyette 15 percenként ellenőrizzük",
  "this folder is not on this computer right now": "ez a mappa most nincs meg ezen a gépen",
  "this system does not let Monti watch folders — checked every 15 minutes instead":
    "ez a rendszer nem engedi, hogy a Monti figyelje a mappákat — helyette 15 percenként ellenőrizzük",
  Stop: "Leállítás",
  "Sync now": "Szinkronizálás most",
  "Settings for this pair": "A szinkronizálási pár beállításai",
  "\"{name}\" has not been synced yet. Monti will compare {local} and {remote} and make them match.":
    "A(z) „{name}” még nincs szinkronizálva. A Monti összehasonlítja a(z) {local} és {remote} mappát, és egyezővé teszi őket.",
  "Measuring the cloud folder…": "A felhőbeli mappa mérése…",
  "{n} files": { one: "{n} fájl", few: "{n} fájl", many: "{n} fájl", other: "{n} fájl" },
  "The cloud side holds {size} in {files}.": "A felhőben {size} található, összesen {files}.",
  "The cloud side holds {size} in {files}; this computer has {free} free.":
    "A felhőben {size} található, összesen {files}; ezen a számítógépen {free} szabad hely van.",
  "It will not all fit — leave some folders out first.":
    "Nem fog minden elférni — először hagyjon ki néhány mappát.",
  "Sync of \"{name}\" could not start: {error}":
    "A(z) „{name}” szinkronizálása nem indult el: {error}",
  "Files were deleted": "Fájlok törlődtek",
  "{n} of {total} file(s) are gone from one side of \"{name}\". Syncing will remove them from the other side too.":
    { one: "{n} / {total} fájl eltűnt a(z) „{name}” szinkronizálási pár egyik oldaláról. A szinkronizálás a másik oldalról is eltávolítja őket.", few: "{n} / {total} fájl eltűnt a(z) „{name}” szinkronizálási pár egyik oldaláról. A szinkronizálás a másik oldalról is eltávolítja őket.", many: "{n} / {total} fájl eltűnt a(z) „{name}” szinkronizálási pár egyik oldaláról. A szinkronizálás a másik oldalról is eltávolítja őket.", other: "{n} / {total} fájl eltűnt a(z) „{name}” szinkronizálási pár egyik oldaláról. A szinkronizálás a másik oldalról is eltávolítja őket." },
  "Files are gone from one side of \"{name}\". Syncing will remove them from the other side too.":
    "Fájlok tűntek el a(z) „{name}” szinkronizálási pár egyik oldaláról. A szinkronizálás a másik oldalról is eltávolítja őket.",
  "on this computer: {path}": "ezen a számítógépen: {path}",
  "in the cloud: {path}": "a felhőben: {path}",
  "if this is not what you expected, cancel and check both folders first":
    "ha nem erre számított, mondja le, és először ellenőrizze mindkét mappát",
  "Delete them": "Törlés",
  "Stop asking for this pair": "Ne kérdezzen rá többé ennél a szinkronizálási párnál",
  "syncing — {n} file(s), {size}": { one: "szinkronizálás — {n} fájl, {size}", few: "szinkronizálás — {n} fájl, {size}", many: "szinkronizálás — {n} fájl, {size}", other: "szinkronizálás — {n} fájl, {size}" },
  "syncing — checking {n} file(s)": { one: "szinkronizálás — {n} fájl ellenőrzése", few: "szinkronizálás — {n} fájl ellenőrzése", many: "szinkronizálás — {n} fájl ellenőrzése", other: "szinkronizálás — {n} fájl ellenőrzése" },
  "Sync of \"{name}\" failed: {error}": "A(z) „{name}” szinkronizálása nem sikerült: {error}",
  "Monti: sync failed": "Monti: a szinkronizálás nem sikerült",
  "\"{name}\" did not finish: {error}": "A(z) „{name}” nem fejeződött be: {error}",

  // ütközések
  "{n} file(s) changed on both sides": { one: "{n} fájl változott mindkét oldalon", few: "{n} fájl változott mindkét oldalon", many: "{n} fájl változott mindkét oldalon", other: "{n} fájl változott mindkét oldalon" },
  "no current version — both sides were renamed":
    "nincs jelenlegi verzió — mindkét oldalt átnevezték",
  "Ask before deleting files on the other side":
    "Kérdezzen rá, mielőtt fájlokat töröl a másik oldalon",
  "lost track of this run — start it again to be sure":
    "a futás állapota már nem követhető — indítsa újra, hogy biztos lehessen benne",
  "the two sides no longer line up — the next run compares them from scratch":
    "a két oldal már nem illeszkedik — a következő futás elölről hasonlítja össze őket",
  "Could not unmount everything": "Nem sikerült mindent leválasztani",
  "keep current": "a jelenlegi megtartása",
  "Delete this older copy": "A régebbi másolat törlése",
  "keep this": "ennek megtartása",
  "Put this copy back under the original name": "A másolat visszahelyezése az eredeti név alá",
  "keep both": "mindkettő megtartása",
  "Rename it to “(copy)” and stop calling it a conflict":
    "Nevezze át „(copy)” utótaggal, és többé ne tekintse ütközésnek.",

  // a pár ablaka
  "{name} — sync settings": "{name} — szinkronizálási beállítások",
  "Connect a cloud first — there is nothing to sync with.":
    "Először csatlakoztasson egy felhőt — nincs mivel szinkronizálni.",
  "\"{name}\" will sync from scratch once": "A(z) „{name}” egyszer elölről szinkronizál",
  "You changed which folders this pair carries.": "Megváltoztatta, hogy mely mappák tartoznak ehhez a szinkronizálási párhoz.",
  "The next sync compares both sides fully and merges them, keeping the newer copy of anything that differs.":
    "A következő szinkronizálás teljesen összehasonlítja és egyesíti a két oldalt. Ha egy fájl vagy mappa eltér, a rendszer az újabb verziót tartja meg.",
  "Nothing is deleted by that run, and folders you left out are simply not touched again.":
    "Az a futás semmit sem töröl, a kihagyott mappákhoz pedig egyszerűen többé nem nyúl.",
  "Stop syncing \"{name}\"?": "Leállítja a(z) „{name}” szinkronizálását?",
  "Monti forgets this pair. Nothing is deleted:": "A Monti többé nem kezeli ezt a szinkronizálási párt. Semmi sem törlődik:",
  "{path} stays exactly as it is": "{path} pontosan úgy marad, ahogy van",
  "the two simply stop being kept the same": "a két mappa szinkronizálása megszűnik",
  "Stop syncing": "Szinkronizálás leállítása",

  // a meghajtó beállításainak ablaka
  "{name} — settings": "{name} — beállítások",
  "Remove this drive": "Meghajtó eltávolítása",
  "Monti stops managing it. The files in your cloud are not touched.":
    "A Monti felhagy a kezelésével. A felhőben lévő fájlok érintetlenek maradnak.",
  "unchanged — enter a new one to replace": "változatlan — írjon be újat a cseréhez",
  "Using your own API key.": "Saját API-kulcsot használ.",
  "Using the key rclone shares — Google stops accepting it during 2026, so this drive needs its own before then.":
    "Az rclone közös kulcsát használja — a Google 2026 folyamán megszünteti az elfogadását, ezért ennek a meghajtónak addig saját kulcsra van szüksége.",
  "Using the key rclone shares with every user, which means sharing the provider's rate limits with them too. Your own key has its own limits.":
    "Az rclone minden felhasználóval közös kulcsát használja, ami azt jelenti, hogy a felhőszolgáltató sebességkorlátait is megosztja velük. A saját kulcsnak saját korlátai vannak.",
  "{limit} · e.g. 10G": "{limit} · pl. 10G",
  "counting…": "számolás…",
  "nothing cached": "a gyorsítótár üres",
  "Unmount the drive first — rclone is using these files right now":
    "Először válassza le a meghajtót — az rclone most éppen használja ezeket a fájlokat",
  "Delete the downloaded copies kept on this computer":
    "Az ezen a számítógépen tartott letöltött másolatok törlése",
  "Clear the local cache?": "Törli a helyi gyorsítótárat?",
  "{size} of downloaded copies of \"{name}\" will be deleted from this computer.":
    "A(z) „{name}” letöltött másolataiból {size} törlődik erről a számítógépről.",
  "They download again the next time you open them.":
    "A következő megnyitáskor újra letöltődnek.",
  "\"{value}\" is not a size — try something like 500M or 10G.":
    "A(z) „{value}” nem méret — próbáljon valami ilyet: 500M vagy 10G.",
  "\"{value}\" is not a folder — give a full path, or ~/ to start from home.":
    "A(z) „{value}” nem mappa — adjon meg teljes elérési utat, vagy kezdje az útvonalat ~/ jellel, hogy a saját mappából induljon.",
  "\"{value}\" is not a duration — try something like 30m, 24h or 7d.":
    "A(z) „{value}” nem időtartam — próbáljon valami ilyet: 30m, 24h vagy 7d.",
  "Enter the Client secret that pairs with the new Client ID.":
    "Adja meg az új Client ID-hez tartozó Client secretet.",
  "Enter the Client ID that pairs with this Client secret.":
    "Adja meg ehhez a Client secrethez tartozó Client ID-t.",
  "Remount \"{name}\" now?": "Újracsatolja a(z) „{name}” meghajtót most?",
  "The folders you chose apply from the next mount on.":
    "A kiválasztott mappák a következő csatolástól lépnek életbe.",
  "Monti unmounts the drive and mounts it again — a few seconds.":
    "A Monti leválasztja, majd újracsatolja a meghajtót — ez csak néhány másodpercig tart.",
  "Files open from that folder right now would lose their connection.":
    "Azok az alkalmazások, amelyek jelenleg ebből a mappából megnyitott fájlokat használnak, elveszíthetik a kapcsolatot ezekkel a fájlokkal.",
  Remount: "Újracsatolás",

  // tárhely és átvitel
  "Only {left} left on this disk. Clear a drive's cache in its settings, or lower its cache size limit.":
    "Ezen a lemezen már csak {left} szabad hely van. Törölje egy meghajtó gyorsítótárát a beállításaiban, vagy csökkentse a gyorsítótár méretkorlátját.",
  "Monti: this disk is nearly full": "Monti: ez a lemez majdnem tele van",
  "Only {left} left. Clear a drive's cache or lower its limit.":
    "Már csak {left} szabad hely van. Törölje egy meghajtó gyorsítótárát, vagy csökkentse a korlátját.",
  "Nothing transferred since the engine started.": "A motor indítása óta nem történt átvitel.",
  "(unnamed)": "(névtelen)",
  failed: "nem sikerült",
  checked: "ellenőrizve",
  "not installed": "nincs telepítve",

  // a motor telepítése
  "Downloading rclone… (10–40 MB)": "Az rclone letöltése… (10–40 MB)",
  "Downloading rclone… {percent}% of {size}": "Az rclone letöltése… {percent}% / {size}",
  "Downloading rclone… {size}": "Az rclone letöltése… {size}",
  "Done — installed to {path}. Takes effect on the next engine restart.":
    "Kész — telepítve ide: {path}. A motor következő újraindításakor lép életbe.",
  "Done!": "Kész!",
  "Tray isn't available on this desktop — closing the window quits Monti. (On Arch/Manjaro: install libayatana-appindicator.)":
    "A rendszertálca nem érhető el ezen az asztali környezeten — az ablak bezárásával kilép a Montiból. (Arch/Manjaro rendszeren telepítse a libayatana-appindicator csomagot.)",

  // tálca
  "{n} drive(s) are still uploading": { one: "Még {n} meghajtó tölt fel fájlokat.", few: "Még {n} meghajtó tölt fel fájlokat.", many: "Még {n} meghajtó tölt fel fájlokat.", other: "Még {n} meghajtó tölt fel fájlokat." },
  "{drives} — open Monti to unmount anyway.":
    "{drives} — nyissa meg a Montit, hogy mindenképpen leválassza.",
  "“{name}” is still uploading": "A(z) „{name}” még tölt fel fájlokat.",
  "{n} file(s) have not reached the cloud yet. Open Monti to unmount anyway.":
    { one: "{n} fájl még nem érte el a felhőt. Nyissa meg a Montit, hogy mindenképpen leválassza.", few: "{n} fájl még nem érte el a felhőt. Nyissa meg a Montit, hogy mindenképpen leválassza.", many: "{n} fájl még nem érte el a felhőt. Nyissa meg a Montit, hogy mindenképpen leválassza.", other: "{n} fájl még nem érte el a felhőt. Nyissa meg a Montit, hogy mindenképpen leválassza." },
  "Could not mount “{name}”": "Nem sikerült csatolni a(z) „{name}” meghajtót",
  "Could not unmount “{name}”": "Nem sikerült leválasztani a(z) „{name}” meghajtót",

  // felhő hozzáadása
  "⏳ Connecting…": "⏳ Csatlakozás…",
  "Server URL is required.": "A szerver URL-címe kötelező.",
  "Access key ID and Secret access key are required.":
    "A hozzáférési kulcs azonosítóját és a titkos hozzáférési kulcsot is meg kell adni.",
  "Endpoint is required for non-Amazon S3 services.":
    "A nem Amazon S3-szolgáltatásokhoz végpont szükséges.",
  "Add a drive first — an encrypted drive lives inside one.":
    "Először adjon hozzá egy meghajtót — a titkosított meghajtó egy meglévő meghajtón belül jön létre.",
  "A password is required — that is the whole point.":
    "Jelszó szükséges — éppen ez a lényeg.",
  "The two passwords are not the same.": "A két jelszó nem egyezik.",
  "Please confirm the password is written down: it cannot be recovered.":
    "Erősítse meg, hogy a jelszót felírta: nem lehet visszaállítani.",

  // tálca
  "Open Monti": "Monti megnyitása",
  Quit: "Kilépés",
  "Engine stopped": "Motor leállt",
  "Engine running": "Motor fut",
  "Engine running · {mounted} of {total} mounted":
    "Motor fut · {mounted} / {total} csatolva",
  "Mount “{name}”": "A(z) „{name}” csatolása",
  "Unmount “{name}”": "A(z) „{name}” leválasztása",
  "All {n} drives in Monti…": { one: "A Montiban lévő összes meghajtó ({n})…", few: "A Montiban lévő összes meghajtó ({n})…", many: "A Montiban lévő összes meghajtó ({n})…", other: "A Montiban lévő összes meghajtó ({n})…" },
  "Unmount all {n} drives": { one: "Az összes {n} meghajtó leválasztása", few: "Az összes {n} meghajtó leválasztása", many: "Az összes {n} meghajtó leválasztása", other: "Az összes {n} meghajtó leválasztása" },
  "Monti — engine stopped": "Monti — a motor leállt",
  "Monti — no drives mounted": "Monti — nincs csatolt meghajtó",
  "Monti — {n} drives mounted": { one: "Monti — {n} meghajtó csatolva", few: "Monti — {n} meghajtó csatolva", many: "Monti — {n} meghajtó csatolva", other: "Monti — {n} meghajtó csatolva" },

    // ---------- titkosított konfiguráció ----------
  "Your rclone config is locked": "Az rclone-konfiguráció jelszóval védett",
  "unlock.what":
    "Ez a jelszó az, amelyet az rclone a terminálban kér, nem pedig valamelyik belső " +
    "meghajtó jelszava. A memóriában marad, lemezre nem íródik.",
  "Config password": "Konfigurációs jelszó",
  Unlock: "Feloldás",
  "The saved password no longer opens this config.":
    "A mentett jelszó már nem nyitja meg ezt a konfigurációt.",
  "That is not the password for this config file. It is the one rclone asks for when you run it in a terminal — not a password for any of the drives inside.":
    "Ez nem ehhez a konfigurációs fájlhoz tartozó jelszó. Azt a jelszót kell megadnia, amelyet az rclone kér, " +
    "amikor a terminálban futtatja — nem valamelyik belső meghajtó jelszavát.",
  "drives.locked.hint":
    "A meghajtók továbbra is a helyükön vannak, de az rclone nem teszi őket elérhetővé, " +
    "amíg meg nem kapja azt a jelszót, amellyel ezen a számítógépen a konfiguráció védve van.",
  "Enter the password": "Jelszó megadása",
  "The rclone config is still locked.": "Az rclone-konfiguráció továbbra is zárolva van.",
  "The rclone config is locked.": "Az rclone-konfiguráció jelszóval van zárva.",
  "Open Monti and enter the password first.":
    "Nyissa meg a Montit, és először adja meg a jelszót.",

  // ---------- jelszó az rclone konfigurációján ----------
  "Your connections file": "A kapcsolatokat tartalmazó fájl",
  "cfglock.note":
    "Az rclone jelszóval tudja védeni ezt a fájlt. Ilyenkor a fájl tartalmából nem olvashatók ki a " +
    "felhőszolgáltatások beállításai és a hozzájuk tartozó kulcsok. A Monti akkor kéri a jelszót, " +
    "amikor szüksége van a fájlra. A jelszót működés közben a memóriában tartja, és sehová sem írja ki.",
  "under a password": "jelszóval védve",
  "readable by anything on this computer": "ezen a számítógépen bármely, az Ön felhasználói fiókjával futó folyamat elolvashatja",
  "not created yet": "még nincs létrehozva",
  "cannot tell": "nem állapítható meg",
  "Set a password": "Jelszó beállítása",
  "Change password": "Jelszó módosítása",
  "Remove the password": "Jelszó eltávolítása",
  "Set a config password": "Jelszó beállítása a konfigurációhoz",
  "Change the config password": "A konfigurációs jelszó módosítása",
  "Remove the config password": "A konfigurációs jelszó eltávolítása",
  "Current password": "Jelenlegi jelszó",
  "New password": "Új jelszó",
  "Type it again": "Írja be még egyszer",
  "Set the password": "Jelszó beállítása",
  "Change it": "Módosítás",
  "Remove it": "Eltávolítás",
  "The two do not match.": "A kettő nem egyezik.",
  "That is not the password this config has now.":
    "Ez nem a konfiguráció jelenlegi jelszava.",
  "Keep it somewhere safe. A config password cannot be recovered — not by Monti, not by rclone, not by your provider: without it this file and every cloud in it are lost.":
    "Tartsa biztonságos helyen. A konfigurációs jelszó nem állítható vissza — sem a Monti, " +
    "sem az rclone, sem a felhőszolgáltató nem tudja visszaállítani. Ha elveszíti, a konfigurációs " +
    "fájl és az abban beállított összes felhő elérhetetlenné válik.",
  "The new password replaces the old one for the whole file. Anything else that opens this config — rclone in a terminal — needs the new one from now on.":
    "Az új jelszó a teljes konfigurációs fájlban felváltja a régit. Ettől kezdve minden olyan programnak, " +
    "amely megnyitja ezt a fájlt — például a terminálban futtatott rclone-nak — az új jelszót kell használnia.",
  "The file goes back to being readable by anything running as you: the names of your clouds and the keys to them.":
    "A fájl ismét olvashatóvá válik az Ön felhasználói fiókjával futó folyamatok számára. " +
    "A fájl tartalmazza a felhőszolgáltatások nevét és a hozzájuk tartozó kulcsokat.",

  // ---------- mértékegységek ----------
  GB: "GB",
  MB: "MB",
  kB: "kB",
  "MB/s": "MB/s",
  "kB/s": "kB/s",
  "B/s": "B/s",
  "Problem report": "Hibajelentés",
  "Collect a problem report": "Hibajelentés összeállítása",
  "Nothing has left this computer. Read it, then paste it wherever you are reporting the problem.":
    "Semmi sem hagyta el ezt a számítógépet. Olvassa el, majd illessze be oda, ahol a hibát jelenti.",
  "Chosen: {folder}":
    "Kiválasztva: {folder}",
  "Chosen: the whole drive":
    "Kiválasztva: a teljes meghajtó",
  "The whole drive":
    "A teljes meghajtó",
  "Choose a cloud first.":
    "Először válasszon felhőt.",
  "Pick the folder to use. Open a folder to see what is inside it.":
    "Válassza ki a használni kívánt mappát. Bontsa ki a mappát, hogy lássa a tartalmát.",
  "Could not open the link":
    "Nem sikerült megnyitni a hivatkozást",
  "Letters, digits, - and _ only.":
    "Csak betűk, számjegyek, - és _ használhatók.",
  "A drive named \"{name}\" already exists.":
    "Már létezik „{name}” nevű meghajtó.",
  "Use {name}":
    "{name} használata",
  "Generate a password":
    "Jelszó generálása",
  "Hide the password":
    "Jelszó elrejtése",
  "Show the password":
    "Jelszó megjelenítése",
  "Found on this computer:":
    "Ezen a számítógépen található:",
  "Which drive?": "Melyik meghajtó?",
  "This account has more than one drive. Choose the one you want as a folder on this computer.":
    "Ehhez a fiókhoz több meghajtó tartozik. Válassza ki azt, amelyiket mappaként szeretné ezen a számítógépen.",
  "Use this drive": "A meghajtó használata",
  "error.testingkey": `A <b>Testing</b> állapotú alkalmazásnak adott hozzáférés pontosan hét nap után lejár — az újbóli bejelentkezés
    csak újabb egy hétre biztosít hozzáférést.
    <a href="https://console.cloud.google.com/auth/audience" class="ext">Tegye közzé
    az alkalmazást</a> egyszer (Audience → Publish app), majd jelentkezzen be újra —
    ezután a hozzáférés nem jár le hét nap után.`,
  "“{name}”: a Google key that is still in Testing stops working on {date}.":
    "„{name}”: a Testing állapotban lévő Google-kulcs eddig érvényes: {date}.",
  "key.testingnote": `A Monti nem látja az alkalmazás állapotát, Ön viszont
    igen: ha még mindig <b>Testing</b>,
    <a href="https://console.cloud.google.com/auth/audience" class="ext">tegye
    közzé az alkalmazást</a> (Audience → Publish app), és jelentkezzen be újra.
    Ezután a bejelentkezés nem jár le.`,
  "“{name}” dropped off — putting it back, next try in {wait}s.":
    "A(z) „{name}” lecsatlakozott — visszakapcsolom, a következő próba {wait} másodperc múlva.",
  "Waiting to upload": "Feltöltésre vár",
  "Waiting to upload — {name}": "Feltöltésre vár — {name}",
  "outbox.note": `Ezen a gépen már el van mentve, de a felhőbe még nem jutott
    el. A Monti magától újrapróbálkozik, és minden sikertelen kísérlet után
    tovább vár — amíg vissza nem tér a hálózat, vagy amíg Ön nem szól.`,
  "Send all now": "Mind elküldése most",
  "Send now": "Küldés most",
  "Nothing waiting — everything is in the cloud.": "Semmi sem vár — minden a felhőben van.",
  "uploading now": "most töltődik fel",
  "Waiting to upload: {n}": "Feltöltésre vár: {n}",
  "attempts: {n}": "próbálkozás: {n}",

  // "Mount at login": the drive's own systemd service.
  "Mount at login, without Monti": "Csatolás bejelentkezéskor, Monti nélkül",
  "Turn on": "Bekapcsolás",
  "Turn off": "Kikapcsolás",
  "Mounted by the service Monti set up to mount it at login.": "A Monti által bejelentkezéskori csatoláshoz beállított szolgáltatás csatolta.",
  "mounted · at login": "csatolva · bejelentkezéskor",
  "The service that mounts this drive at login is not running. See: journalctl --user -u {unit}": "A meghajtót bejelentkezéskor csatoló szolgáltatás nem fut. Nézze meg: journalctl --user -u {unit}",
  "not mounted · service": "nincs csatolva · szolgáltatás",
  "This drive is mounted by the service Monti set up to mount it at login.": "Ezt a meghajtót az a szolgáltatás csatolta, amelyet a Monti állított be a bejelentkezéskori csatoláshoz.",
  "The service stays on: the drive comes back at the next login. Turn it off in this drive's settings to stop that.": "A szolgáltatás bekapcsolva marad: a meghajtó a következő bejelentkezéskor visszatér. Kapcsolja ki a meghajtó beállításaiban, ha ezt nem szeretné.",
  "A service called {unit} is already here, and Monti did not write it. Monti will not touch it.": "Már van egy {unit} nevű szolgáltatás, és nem a Monti írta. A Monti nem nyúl hozzá.",
  "On — {unit} mounts this drive at login.": "Bekapcsolva — a(z) {unit} csatolja ezt a meghajtót bejelentkezéskor.",
  "On — {unit} mounts this drive at login, but it is not mounted now.": "Bekapcsolva — a(z) {unit} bejelentkezéskor csatolja, de most nincs csatolva.",
  "Off — the drive is mounted by Monti, so it needs Monti to be running.": "Kikapcsolva — a meghajtót a Monti csatolja, ezért a Montinak futnia kell.",
  "The service mounts this drive at login — Monti does not need to.": "A szolgáltatás csatolja a meghajtót bejelentkezéskor — a Montinak nem kell.",
  "Mount \"{name}\" at login?": "Csatolja a(z) „{name}” meghajtót bejelentkezéskor?",
  "Monti writes the systemd service {unit} and starts it now.": "A Monti létrehozza a(z) {unit} systemd-szolgáltatást, és most elindítja.",
  "The drive is mounted when you log in, whether or not Monti starts.": "A meghajtó bejelentkezéskor csatolódik, akkor is, ha a Monti nem indul el.",
  "If the mount stops, systemd puts it back.": "Ha a csatolás megszakad, a systemd visszaállítja.",
  "It uses the same folder, cache limit and hidden folders as Monti does.": "Ugyanazt a mappát, gyorsítótár-korlátot és rejtett mappákat használja, mint a Monti.",
  "Turning this off stops the service and deletes the file.": "A kikapcsolás leállítja a szolgáltatást, és törli a fájlját.",
  "The drive is unmounted first and mounted again by the service. Files open from it will be interrupted.": "A meghajtót előbb leválasztjuk, majd a szolgáltatás csatolja újra. A róla megnyitott fájlok megszakadnak.",
  "Something else has this drive mounted already. Unmount it first.": "Ezt a meghajtót már csatolta valami más. Előbb válassza le.",
  "Unmount this drive first — it is mounted outside Monti.": "Előbb válassza le ezt a meghajtót — a Montin kívül van csatolva.",
  "{name} will be mounted at login": "A(z) {name} bejelentkezéskor csatolódik",
  "Stop mounting \"{name}\" at login?": "Ne csatolja többé a(z) „{name}” meghajtót bejelentkezéskor?",
  "The service {unit} is stopped and its file deleted.": "A(z) {unit} szolgáltatás leáll, a fájlja törlődik.",
  "The drive is unmounted now.": "A meghajtó most leválasztásra kerül.",
  "Mount it from its card, or tick “Mount automatically” to have Monti do it.": "Csatolja a kártyájáról, vagy jelölje be a „Csatolás automatikusan” lehetőséget, hogy a Monti tegye.",

  // Carrying a drive to a server: the row, the dialog, the text.
  "Take this drive to another machine": "A meghajtó átvitele másik gépre",
  "export.row": "A szolgáltatásfájl és a parancsok egy szerverhez vagy NAS-hoz, az itt választott mappával és korlátokkal. Semmi nem kerül elküldésre.",
  "Show…": "Mutasd…",
  "On another machine": "Másik gépen",
  "export.note": "Másolja át a másik gépre, és kövesse ott a lépéseket. Bejelentkezést nem tartalmaz — az 1. lépés mondja el, hogyan jut el oda biztonságosan. Maga a szöveg angol: fájl és parancsok a terminálhoz.",
  "Take \"{name}\" to another machine": "A(z) „{name}” átvitele másik gépre",
};
