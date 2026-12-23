// All site text. en and tr are complete; the others have a home page and link to the
// English guides. de, es, pt-BR and fr need review by native speakers.
export const langs = {
  en: {
    name: "English", dir: "", dec: ".",
    title: "HushWatt: Performance, Balanced and Quiet mode switcher for Windows 11",
    desc: "Free tray app for Windows 11 laptops. Switch between Performance, Balanced and Quiet, with separate choices for plugged in and on battery. No admin rights.",
    h1: "Power modes in one click, for Windows 11 laptops",
    lead: "Performance, Balanced or Quiet from the taskbar, with separate choices for plugged in and on battery. If Windows runs something else than you picked, HushWatt tells you why.",
    dl: "Download for Windows", src: "Source code", meta: "Free and open source. No administrator rights.",
    modes: ["Performance", "Balanced", "Quiet"],
    what: ["Windows' best performance mode, no limit.", "Windows' balanced mode, no limit.", "Windows' efficiency mode plus a processor speed limit."],
    power: "Processor power", temp: "Temperature", speed: "Speed",
    measured: "Measured on one laptop (HP ZBook Studio G8, i9-11950H), plugged in, all cores busy. Quiet at 3.4 GHz, single run. Your results will differ.",
    truthH: "It tells you when your mode isn't in effect", truthP: "With energy saver on, Windows keeps the mode you picked but runs its efficiency mode, even when plugged in. HushWatt keeps showing your choice and says why it isn't in effect.",
    quietH: "Quiet that does something", quietP: "On the test laptop, Windows' efficiency mode alone drew as much power under full load as best performance. HushWatt adds a speed limit, which you can change or turn off, and puts the original value back when you leave Quiet or exit. Fan noise hasn't been measured, and the limit doesn't slow the graphics card.",
    factsH: "Small and easy to undo", facts: ["One file of about 470 KB, about 2 MB of private memory", "No driver, service, network access or constant checking", "Uninstalls from Windows' app list and removes its settings", "English, Turkish, German, Spanish, Portuguese and French"],
    limitsH: "Before you install", limits: ["You need a current Windows 11 with separate modes for plugged in and on battery.", "On processors with mixed core types, Quiet sets only the Windows mode for now.", "The setup file isn't signed yet, so Windows may show a SmartScreen warning."],
    guidesH: "Guides", inEnglish: "", foot: "Independent project, not affiliated with HP or Microsoft. Product names belong to their owners.", home: "Home",
    shot: "HushWatt window: Balanced is chosen, and a note says energy saver is on",
    language: "Language", by: "Made by {}", license: "MIT License",
  },
  tr: {
    name: "Türkçe", dir: "tr", dec: ",",
    title: "HushWatt: Windows 11 için performans, dengeli ve sessiz mod",
    desc: "Windows 11 dizüstüler için ücretsiz tepsi uygulaması. Performans, Dengeli ve Sessiz arasında geçiş; priz ve batarya için ayrı seçim. Yönetici yetkisi gerekmez.",
    h1: "Windows 11 dizüstünde tek tıkla güç modu",
    lead: "Görev çubuğundan Performans, Dengeli ya da Sessiz; priz ve batarya için ayrı ayrı. Windows seçtiğinden başka bir mod uyguluyorsa HushWatt nedenini söyler.",
    dl: "Windows için indir", src: "Kaynak kodu", meta: "Ücretsiz ve açık kaynak. Yönetici yetkisi istemez.",
    modes: ["Performans", "Dengeli", "Sessiz"],
    what: ["Windows'un en iyi performans modu, sınır yok.", "Windows'un dengeli modu, sınır yok.", "Windows'un verimlilik modu ve işlemciye hız sınırı."],
    power: "İşlemci gücü", temp: "Sıcaklık", speed: "Hız",
    measured: "Tek dizüstünde ölçüldü (HP ZBook Studio G8, i9-11950H): prizde, bütün çekirdekler yüklü. Sessiz 3,4 GHz'de, tek tur. Senin sonucun farklı olur.",
    truthH: "Seçtiğin mod uygulanmıyorsa söyler", truthP: "Enerji tasarrufu açıkken Windows seçtiğin modu saklar ama verimlilik modunu uygular, prizde bile. HushWatt seçimini göstermeyi sürdürür ve neden uygulanmadığını yazar.",
    quietH: "İşe yarayan bir sessiz mod", quietP: "Deneme dizüstünde Windows'un verimlilik modu, tam yükte en iyi performans kadar güç çekti. HushWatt buna bir hız sınırı ekler. Sınırı değiştirebilir ya da kapatabilirsin; Sessiz'den ayrılınca veya çıkınca özgün değer geri gelir. Fan sesi ölçülmedi ve sınır ekran kartını yavaşlatmaz.",
    factsH: "Küçük ve kolayca geri alınır", facts: ["Yaklaşık 470 KB'lık tek dosya, yaklaşık 2 MB özel bellek", "Sürücü, hizmet, ağ erişimi ya da sürekli yoklama yok", "Windows'un uygulama listesinden kaldırılır, ayarlarını da siler", "Türkçe, İngilizce, Almanca, İspanyolca, Portekizce ve Fransızca"],
    limitsH: "Kurmadan önce", limits: ["Priz ve batarya için ayrı mod sunan güncel bir Windows 11 gerekir.", "Farklı çekirdek türleri olan işlemcilerde Sessiz şimdilik yalnız Windows modunu değiştirir.", "Kurulum dosyası henüz imzalı değil; Windows SmartScreen uyarısı gösterebilir."],
    guidesH: "Rehberler", inEnglish: "", foot: "Bağımsız projedir; HP ya da Microsoft ile bağlantısı yoktur. Ürün adları sahiplerine aittir.", home: "Ana sayfa",
    shot: "HushWatt penceresi: Dengeli seçili, notta enerji tasarrufunun açık olduğu yazıyor",
    language: "Dil", by: "Yapan: {}", license: "MIT Lisansı",
  },
  de: {
    name: "Deutsch", dir: "de", dec: ",",
    title: "HushWatt: Leistung, Ausgewogen und Leise für Windows 11",
    desc: "Kostenlose Tray-App für Windows-11-Laptops. Zwischen Leistung, Ausgewogen und Leise wechseln, getrennt für Netz- und Akkubetrieb. Ohne Administratorrechte.",
    h1: "Energiemodi für Windows-11-Laptops mit einem Klick",
    lead: "Leistung, Ausgewogen oder Leise direkt aus der Taskleiste, getrennt für Netz- und Akkubetrieb. Nutzt Windows einen anderen Modus als gewählt, nennt HushWatt den Grund.",
    dl: "Für Windows herunterladen", src: "Quellcode", meta: "Kostenlos und quelloffen. Keine Administratorrechte.",
    modes: ["Leistung", "Ausgewogen", "Leise"],
    what: ["Beste Leistung in Windows, ohne Grenze.", "Ausgewogener Windows-Modus, ohne Grenze.", "Effizienzmodus von Windows plus Taktgrenze."],
    power: "Prozessorleistung", temp: "Temperatur", speed: "Tempo",
    measured: "Gemessen auf einem Laptop (HP ZBook Studio G8, i9-11950H), Netzbetrieb, alle Kerne ausgelastet. Leise mit 3,4 GHz, ein Durchlauf. Deine Werte weichen ab.",
    truthH: "Sagt, wenn dein Modus nicht gilt", truthP: "Ist der Energiesparmodus an, merkt sich Windows deine Auswahl, nutzt aber den Effizienzmodus, auch im Netzbetrieb. HushWatt zeigt weiter deine Auswahl und sagt, warum sie gerade nicht gilt.",
    quietH: "Ein leiser Modus, der etwas bewirkt", quietP: "Auf dem Testgerät brauchte der Effizienzmodus unter Volllast so viel Strom wie die beste Leistung. HushWatt ergänzt eine Taktgrenze, die du ändern oder abschalten kannst, und stellt den alten Wert danach wieder her. Die Lautstärke wurde nicht gemessen; die Grafikkarte wird nicht gebremst.",
    factsH: "Klein und leicht rückgängig zu machen", facts: ["Eine Datei mit rund 470 KB, etwa 2 MB privater Speicher", "Kein Treiber, kein Dienst, kein Netzwerkzugriff", "Über die Windows-App-Liste entfernbar, samt Einstellungen", "Deutsch, Englisch, Türkisch, Spanisch, Portugiesisch und Französisch"],
    limitsH: "Vor der Installation", limits: ["Nötig ist ein aktuelles Windows 11 mit getrennten Modi für Netz und Akku.", "Bei Prozessoren mit verschiedenen Kerntypen setzt Leise vorerst nur den Windows-Modus.", "Die Setup-Datei ist noch nicht signiert; Windows zeigt evtl. eine SmartScreen-Warnung."],
    guidesH: "Anleitungen", inEnglish: " (Englisch)", foot: "Unabhängiges Projekt ohne Verbindung zu HP oder Microsoft. Produktnamen gehören ihren Inhabern.", home: "Startseite",
    shot: "HushWatt-Fenster: Ausgewogen ist gewählt, ein Hinweis nennt den Energiesparmodus",
    language: "Sprache", by: "Entwickelt von {}", license: "MIT-Lizenz",
  },
  es: {
    name: "Español", dir: "es", dec: ",",
    title: "HushWatt: rendimiento, equilibrado y silencioso en Windows 11",
    desc: "App gratuita para portátiles con Windows 11. Cambia entre Rendimiento, Equilibrado y Silencioso, por separado con corriente y con batería. Sin permisos de administrador.",
    h1: "Modos de energía con un clic en Windows 11",
    lead: "Rendimiento, Equilibrado o Silencioso desde la barra de tareas, por separado con corriente y con batería. Si Windows usa otro modo distinto al elegido, HushWatt te dice por qué.",
    dl: "Descargar para Windows", src: "Código fuente", meta: "Gratis y de código abierto. Sin permisos de administrador.",
    modes: ["Rendimiento", "Equilibrado", "Silencioso"],
    what: ["El mejor rendimiento de Windows, sin límite.", "El modo equilibrado de Windows, sin límite.", "El modo eficiente de Windows y un límite de velocidad."],
    power: "Consumo del procesador", temp: "Temperatura", speed: "Velocidad",
    measured: "Medido en un portátil (HP ZBook Studio G8, i9-11950H), con corriente y todos los núcleos ocupados. Silencioso a 3,4 GHz, una sola prueba. Tus resultados serán distintos.",
    truthH: "Avisa cuando tu modo no se aplica", truthP: "Con el ahorro de energía activo, Windows guarda tu elección pero usa su modo eficiente, incluso con corriente. HushWatt sigue mostrando tu elección y explica por qué no se aplica.",
    quietH: "Un modo silencioso que hace algo", quietP: "En el portátil de prueba, el modo eficiente de Windows consumió a plena carga tanto como el mejor rendimiento. HushWatt añade un límite de velocidad, que puedes cambiar o quitar, y después restaura el valor original. No se ha medido el ruido, y el límite no frena la tarjeta gráfica.",
    factsH: "Pequeño y fácil de deshacer", facts: ["Un archivo de unos 470 KB y unos 2 MB de memoria privada", "Sin controlador, servicio ni acceso a la red", "Se quita desde la lista de apps de Windows, con sus ajustes", "Español, inglés, turco, alemán, portugués y francés"],
    limitsH: "Antes de instalar", limits: ["Necesitas un Windows 11 actualizado con modos separados para corriente y batería.", "En procesadores con núcleos de distinto tipo, Silencioso solo cambia el modo de Windows por ahora.", "El instalador aún no está firmado; Windows puede mostrar un aviso de SmartScreen."],
    guidesH: "Guías", inEnglish: " (en inglés)", foot: "Proyecto independiente, sin relación con HP ni Microsoft. Los nombres pertenecen a sus dueños.", home: "Inicio",
    shot: "Ventana de HushWatt: Equilibrado elegido y un aviso de que el ahorro de energía está activo",
    language: "Idioma", by: "Hecho por {}", license: "Licencia MIT",
  },
  "pt-BR": {
    name: "Português (Brasil)", dir: "pt-br", dec: ",",
    title: "HushWatt: desempenho, equilibrado e silencioso no Windows 11",
    desc: "App gratuito para notebooks com Windows 11. Alterne entre Desempenho, Equilibrado e Silencioso, com escolhas separadas na tomada e na bateria. Sem permissão de administrador.",
    h1: "Modos de energia com um clique no Windows 11",
    lead: "Desempenho, Equilibrado ou Silencioso na barra de tarefas, com escolhas separadas na tomada e na bateria. Se o Windows usar outro modo, o HushWatt diz o motivo.",
    dl: "Baixar para Windows", src: "Código-fonte", meta: "Gratuito e de código aberto. Sem permissão de administrador.",
    modes: ["Desempenho", "Equilibrado", "Silencioso"],
    what: ["O melhor desempenho do Windows, sem limite.", "O modo equilibrado do Windows, sem limite.", "O modo eficiente do Windows e um limite de velocidade."],
    power: "Consumo do processador", temp: "Temperatura", speed: "Velocidade",
    measured: "Medido em um notebook (HP ZBook Studio G8, i9-11950H), na tomada, com todos os núcleos ocupados. Silencioso em 3,4 GHz, um único teste. Seu resultado será diferente.",
    truthH: "Avisa quando seu modo não está valendo", truthP: "Com a economia de energia ativa, o Windows guarda sua escolha, mas usa o modo eficiente, mesmo na tomada. O HushWatt continua mostrando sua escolha e explica por que ela não está valendo.",
    quietH: "Um modo silencioso que faz diferença", quietP: "No notebook de teste, o modo eficiente do Windows consumiu em carga total tanto quanto o melhor desempenho. O HushWatt adiciona um limite de velocidade, que você pode mudar ou desligar, e depois restaura o valor original. O ruído não foi medido, e o limite não afeta a placa de vídeo.",
    factsH: "Pequeno e fácil de desfazer", facts: ["Um arquivo de cerca de 470 KB e cerca de 2 MB de memória privada", "Sem driver, serviço ou acesso à rede", "Sai pela lista de aplicativos do Windows, junto com as configurações", "Português, inglês, turco, alemão, espanhol e francês"],
    limitsH: "Antes de instalar", limits: ["É preciso um Windows 11 atualizado com modos separados para tomada e bateria.", "Em processadores com núcleos de tipos diferentes, o Silencioso só muda o modo do Windows por enquanto.", "O instalador ainda não é assinado; o Windows pode mostrar um aviso do SmartScreen."],
    guidesH: "Guias", inEnglish: " (em inglês)", foot: "Projeto independente, sem ligação com a HP ou a Microsoft. Os nomes pertencem aos seus donos.", home: "Início",
    shot: "Janela do HushWatt: Equilibrado escolhido e um aviso de que a economia de energia está ativa",
    language: "Idioma", by: "Feito por {}", license: "Licença MIT",
  },
  fr: {
    name: "Français", dir: "fr", dec: ",",
    title: "HushWatt : performance, équilibré et silencieux sous Windows 11",
    desc: "Application gratuite pour portables Windows 11. Passez de Performance à Équilibré ou Silencieux, séparément sur secteur et sur batterie. Sans droits d’administrateur.",
    h1: "Les modes d’alimentation en un clic sous Windows 11",
    lead: "Performance, Équilibré ou Silencieux depuis la barre des tâches, séparément sur secteur et sur batterie. Si Windows utilise un autre mode, HushWatt vous dit pourquoi.",
    dl: "Télécharger pour Windows", src: "Code source", meta: "Gratuit et open source. Sans droits d’administrateur.",
    modes: ["Performance", "Équilibré", "Silencieux"],
    what: ["Les meilleures performances de Windows, sans limite.", "Le mode équilibré de Windows, sans limite.", "Le mode économe de Windows et une limite de vitesse."],
    power: "Consommation du processeur", temp: "Température", speed: "Vitesse",
    measured: "Mesuré sur un portable (HP ZBook Studio G8, i9-11950H), sur secteur, tous les cœurs occupés. Silencieux à 3,4 GHz, un seul essai. Vos résultats seront différents.",
    truthH: "Signale quand votre mode n’est pas appliqué", truthP: "Quand l’économie d’énergie est active, Windows garde votre choix mais utilise son mode économe, même sur secteur. HushWatt continue d’afficher votre choix et dit pourquoi il n’est pas appliqué.",
    quietH: "Un mode silencieux qui agit", quietP: "Sur le portable de test, le mode économe de Windows consommait à pleine charge autant que les meilleures performances. HushWatt ajoute une limite de vitesse, réglable ou désactivable, puis rétablit la valeur d’origine. Le bruit n’a pas été mesuré, et la limite ne ralentit pas la carte graphique.",
    factsH: "Petit et facile à annuler", facts: ["Un fichier d’environ 470 Ko, environ 2 Mo de mémoire privée", "Ni pilote, ni service, ni accès réseau", "Se supprime depuis la liste des applications, avec ses réglages", "Français, anglais, turc, allemand, espagnol et portugais"],
    limitsH: "Avant d’installer", limits: ["Il faut un Windows 11 à jour avec des modes distincts sur secteur et sur batterie.", "Sur les processeurs à cœurs différents, Silencieux ne change que le mode Windows pour l’instant.", "Le programme d’installation n’est pas encore signé ; Windows peut afficher un avertissement SmartScreen."],
    guidesH: "Guides", inEnglish: " (en anglais)", foot: "Projet indépendant, sans lien avec HP ni Microsoft. Les noms appartiennent à leurs propriétaires.", home: "Accueil",
    shot: "Fenêtre HushWatt : Équilibré est choisi et une note signale l’économiseur d’énergie",
    language: "Langue", by: "Créé par {}", license: "Licence MIT",
  },
};

const ms = "https://learn.microsoft.com/en-us/windows-hardware/design/component-guidelines/energy-saver";
const msMode = "https://support.microsoft.com/en-us/article/c2aff038-22c9-f46d-5ca0-78696fdf2de8";
const hp = "https://support.hp.com/in-en/document/ish_5180936-5180983-16";
export const guides = [
  {
    en: { slug: "hp-power-manager-not-working", title: "HP Power Manager not working on Windows 11: what to check",
      desc: "HP Power Manager missing its performance modes or not responding on Windows 11? Check energy saver, the HP app for your model, and the BIOS first.",
      body: `<p>If changing the mode in an HP app does nothing, the app may not be the cause. Go through these in order.</p>
<h2>1. Turn energy saver off</h2><p>Open <b>Settings &gt; System &gt; Power &amp; battery</b> and look at Energy saver. While it is on, Windows <a href="${ms}">doesn't let you change the power mode</a>, and it can be set to stay on even when plugged in. On our test laptop it kept Windows in its efficiency mode although Balanced was selected.</p>
<h2>2. Check that you have the right HP app</h2><p>HP has several apps for different product lines, among them HP Power Manager, HP Command Center and OMEN Gaming Hub. Open HP's support page, enter your model and Windows version, and install what is listed there. An app for another line may start and still do nothing.</p>
<h2>3. Look for System Control</h2><p>HP offers its performance modes in Power Manager <a href="${hp}">only on some models</a>. If you see battery pages but no System Control, your model probably doesn't have them. Where System Control is active, HP says the Windows power modes don't apply, so use one or the other.</p>
<h2>4. Check the BIOS</h2><p>Press F10 while the computer starts. Some business models have a Power Options setting that HP's app depends on, and a setting that keeps the fan running while plugged in. Change them only if you know what they were set to before.</p>
<h2>If your model has no HP modes</h2><p>Windows has its own: <a href="${msMode}">Best power efficiency, Balanced and Best performance</a>, separately for plugged in and on battery. HushWatt switches those from the taskbar and adds a speed limit for quiet work. It doesn't replace HP's firmware modes and can't control the fan directly.</p>` },
    tr: { slug: "hp-power-manager-calismiyor", title: "HP Power Manager Windows 11'de çalışmıyor: nelere bakmalı",
      desc: "HP Power Manager'da performans modları görünmüyor ya da uygulama tepki vermiyor mu? Önce enerji tasarrufuna, modeline uygun HP uygulamasına ve BIOS'a bak.",
      body: `<p>HP uygulamasında modu değiştirmek bir işe yaramıyorsa sorun uygulamada olmayabilir. Sırayla şunlara bak.</p>
<h2>1. Enerji tasarrufunu kapat</h2><p><b>Ayarlar &gt; Sistem &gt; Güç ve pil</b> sayfasında Enerji tasarrufuna bak. Açıkken Windows <a href="${ms}">güç modunu değiştirmene izin vermez</a>; prizdeyken bile açık kalacak biçimde ayarlanabilir. Deneme dizüstümüzde Dengeli seçiliyken Windows bu yüzden verimlilik modunda kaldı.</p>
<h2>2. Doğru HP uygulaması mı?</h2><p>HP'nin farklı ürün aileleri için ayrı uygulamaları var: HP Power Manager, HP Command Center ve OMEN Gaming Hub bunlardan bazıları. HP destek sayfasında modelini ve Windows sürümünü girip orada listeleneni kur. Başka aileye ait uygulama açılsa da işe yaramayabilir.</p>
<h2>3. System Control bölümünü ara</h2><p>HP, Power Manager'daki performans modlarını <a href="${hp}">yalnız bazı modellerde</a> sunuyor. Batarya sayfalarını görüyor ama System Control'ü görmüyorsan modelinde büyük olasılıkla yok. System Control etkinse HP, Windows güç modlarının geçerli olmadığını söylüyor; ikisinden birini kullan.</p>
<h2>4. BIOS'a bak</h2><p>Bilgisayar açılırken F10'a bas. Bazı iş modellerinde HP uygulamasının gerek duyduğu bir Power Options ayarı ve prizdeyken fanı sürekli çalıştıran bir ayar bulunur. Önceki değerini not etmeden değiştirme.</p>
<h2>Modelinde HP modları yoksa</h2><p>Windows'un kendi modları var: <a href="${msMode}">en iyi güç verimliliği, dengeli ve en iyi performans</a>; priz ve batarya için ayrı. HushWatt bunları görev çubuğundan değiştirir ve sessiz çalışma için hız sınırı ekler. HP'nin donanım modlarının yerini tutmaz ve fanı doğrudan yönetemez.</p>` },
  },
  {
    en: { slug: "windows-11-power-mode-no-effect", title: "Windows 11 power mode has no effect? Here is why",
      desc: "Why Best power efficiency may not make a laptop cooler or quieter, what overrides the power mode in Windows 11, and what a processor speed limit changes.",
      body: `<p>There are two different problems behind this: Windows isn't running the mode you picked, or it is and the mode changes less than you expect.</p>
<h2>Another setting is overriding it</h2><ul><li><b>Energy saver.</b> While on, it <a href="${ms}">locks the power mode</a> and Windows runs its efficiency mode.</li><li><b>A custom power plan.</b> Microsoft notes that a custom plan <a href="${msMode}">can prevent changing the power mode</a>. Switch back to Balanced.</li><li><b>Game Mode</b> can take over while a game is running.</li><li><b>The maker's app.</b> Some laptops manage performance themselves.</li></ul>
<h2>The mode runs, but heat stays the same</h2><p>We loaded all cores of one laptop (HP ZBook Studio G8, i9-11950H, plugged in) for 90 seconds per mode, twice:</p>
<div class="scroll"><table><tr><th>Setting</th><th>Power</th><th>Temperature</th><th>Speed</th></tr><tr><td>Best performance</td><td>51 W</td><td>97 °C</td><td>100%</td></tr><tr><td>Balanced</td><td>46 W</td><td>97 °C</td><td>98%</td></tr><tr><td>Best power efficiency</td><td>50 W</td><td>97 °C</td><td>101%</td></tr><tr><td>Balanced, limited to 3.4 GHz</td><td>24 W</td><td>72 °C</td><td>79%</td></tr><tr><td>Balanced, turbo off</td><td>15 W</td><td>64 °C</td><td>60%</td></tr></table></div>
<p>The runs with a limit lasted 60 seconds. Under sustained load the three Windows modes were almost the same here. They differed in short tasks, where Best performance responded faster. Other laptops link the modes to their cooling and can behave differently.</p>
<h2>What does change heat: a speed limit</h2><p>Windows has a hidden "maximum processor frequency" setting in each power plan. These commands limit it to 3.4 GHz while plugged in. Use 0 instead of 3400 to remove the limit:</p>
<pre><code>powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR 75b0ae3f-bce0-45a7-8c89-c9611c25e100 3400
powercfg /setactive SCHEME_CURRENT</code></pre>
<p>HushWatt does this for you in Quiet and restores the original value afterwards.</p>
<h2>If the graphics card is the hot part</h2><p>A processor limit won't cool a busy graphics card. We ran a synthetic graphics load on the same laptop (RTX A3000, plugged in), in Balanced and in Quiet at 3.0 GHz. The card used its full 65 W and settled at about 78 °C both times, at the same speed. In games, limit the frame rate in the game or in the NVIDIA app instead.</p>` },
    tr: { slug: "windows-11-guc-modu-ise-yaramiyor", title: "Windows 11 güç modu işe yaramıyor mu? Nedeni şu olabilir",
      desc: "En iyi güç verimliliği dizüstünü neden serinletmeyebilir, Windows 11'de güç modunu neler ezer ve işlemci hız sınırı neyi değiştirir.",
      body: `<p>Bunun arkasında iki ayrı sorun var: ya Windows seçtiğin modu uygulamıyor ya da uyguluyor ama mod beklediğinden az şey değiştiriyor.</p>
<h2>Başka bir ayar modu eziyor</h2><ul><li><b>Enerji tasarrufu.</b> Açıkken <a href="${ms}">güç modunu kilitler</a> ve Windows verimlilik modunu uygular.</li><li><b>Özel güç planı.</b> Microsoft, özel planın <a href="${msMode}">güç modunu değiştirmeyi engelleyebileceğini</a> belirtiyor. Dengeli plana dön.</li><li><b>Oyun Modu</b> oyun çalışırken devreye girebilir.</li><li><b>Üreticinin uygulaması.</b> Bazı dizüstüler performansı kendisi yönetir.</li></ul>
<h2>Mod çalışıyor ama ısı aynı</h2><p>Tek dizüstünün (HP ZBook Studio G8, i9-11950H, prizde) bütün çekirdeklerini her modda 90 saniye, ikişer kez yükledik:</p>
<div class="scroll"><table><tr><th>Ayar</th><th>Güç</th><th>Sıcaklık</th><th>Hız</th></tr><tr><td>En iyi performans</td><td>51 W</td><td>97 °C</td><td>%100</td></tr><tr><td>Dengeli</td><td>46 W</td><td>97 °C</td><td>%98</td></tr><tr><td>En iyi güç verimliliği</td><td>50 W</td><td>97 °C</td><td>%101</td></tr><tr><td>Dengeli, 3,4 GHz sınırı</td><td>24 W</td><td>72 °C</td><td>%79</td></tr><tr><td>Dengeli, turbo kapalı</td><td>15 W</td><td>64 °C</td><td>%60</td></tr></table></div>
<p>Sınırlı ölçümler 60 saniye sürdü. Sürekli yükte üç Windows modu burada neredeyse aynıydı. Fark kısa işlerde çıktı; en iyi performans daha çabuk tepki verdi. Başka dizüstüler modları soğutmaya bağlayabilir ve farklı davranabilir.</p>
<h2>Isıyı değiştiren ayar: hız sınırı</h2><p>Windows'un her güç planında gizli bir "en yüksek işlemci frekansı" ayarı var. Bu komutlar prizdeyken hızı 3,4 GHz ile sınırlar. Sınırı kaldırmak için 3400 yerine 0 yaz:</p>
<pre><code>powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR 75b0ae3f-bce0-45a7-8c89-c9611c25e100 3400
powercfg /setactive SCHEME_CURRENT</code></pre>
<p>HushWatt bunu Sessiz modda senin yerine yapar ve sonra özgün değeri geri yükler.</p>
<h2>Isınan ekran kartıysa</h2><p>İşlemci sınırı, yoğun çalışan ekran kartını serinletmez. Aynı dizüstünde (RTX A3000, prizde) yapay bir kart yükünü Dengeli'de ve 3,0 GHz'lik Sessiz'de çalıştırdık. Kart ikisinde de 65 W'ın tamamını kullandı, yaklaşık 78 °C'de kaldı ve aynı hızda çalıştı. Oyunlarda bunun yerine kare hızını oyunun ayarından ya da NVIDIA uygulamasından sınırla.</p>` },
  },
];
