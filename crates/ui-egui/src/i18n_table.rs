//! French, Spanish and Esperanto for the English texts that pages show through shared helpers.
//! The English text is the key, so an untranslated text stays readable.

pub(crate) const TABLE: &[(&str, [&str; 3])] = &[
    (
        "Create a machine, download an operating system, or bring a machine from VirtualBox or VMware.",
        [
            "Créez une machine, téléchargez un système, ou reprenez une machine de VirtualBox ou VMware.",
            "Cree una máquina, descargue un sistema operativo o traiga una máquina de VirtualBox o VMware.",
            "Kreu maŝinon, elŝutu operaciumon aŭ alportu maŝinon el VirtualBox aŭ VMware.",
        ],
    ),
    (
        "Select a machine in the list to see its details and start it.",
        [
            "Choisissez une machine dans la liste pour voir ses détails et la démarrer.",
            "Seleccione una máquina de la lista para ver sus detalles e iniciarla.",
            "Elektu maŝinon en la listo por vidi ĝiajn detalojn kaj startigi ĝin.",
        ],
    ),
    (
        "Power is cut first: unsaved work is lost. The files are deleted once the guest has stopped and released its disk. If it still holds the disk after 30 seconds, nothing is removed and the status line says why.",
        [
            "Le courant est d'abord coupé : le travail non enregistré est perdu. Les fichiers sont supprimés une fois l'invité arrêté et son disque libéré. S'il le garde après 30 secondes, rien n'est retiré et la ligne d'état dit pourquoi.",
            "Primero se corta la corriente: se pierde el trabajo sin guardar. Los archivos se borran cuando el invitado se ha detenido y ha liberado su disco. Si lo retiene tras 30 segundos, no se quita nada y la línea de estado explica por qué.",
            "Unue la kurento estas tranĉita: nekonservita laboro perdiĝas. La dosieroj estas forigitaj post kiam la gasto haltis kaj liberigis sian diskon. Se ĝi ankoraŭ tenas ĝin post 30 sekundoj, nenio estas forigita kaj la statlinio diras kial.",
        ],
    ),
    (
        "This machine is running. Removing it cuts power first: unsaved work will be lost and the guest disk may be damaged.",
        [
            "Cette machine est en marche. La retirer coupe d'abord le courant : le travail non enregistré sera perdu et le disque de l'invité peut être abîmé.",
            "Esta máquina está en marcha. Quitarla corta primero la corriente: se perderá el trabajo sin guardar y el disco del invitado puede dañarse.",
            "Ĉi tiu maŝino funkcias. Forigi ĝin unue tranĉas la kurenton: nekonservita laboro perdiĝos kaj la disko de la gasto povas difektiĝi.",
        ],
    ),
    (
        "It has no disk. External ISOs are kept.",
        [
            "Elle n'a pas de disque. Les ISO externes sont conservés.",
            "No tiene disco. Las ISO externas se conservan.",
            "Ĝi ne havas diskon. Eksteraj ISO-dosieroj estas konservataj.",
        ],
    ),
    (
        "Suspended: the guest's memory is saved in its folder. Resume continues where it stopped. Settings and disk changes wait until it has been resumed and shut down, or its saved state is discarded.",
        [
            "En veille : la mémoire de l'invité est enregistrée dans son dossier. Reprendre continue là où il s'est arrêté. Les réglages et les disques attendent qu'il soit repris puis éteint, ou que l'état enregistré soit abandonné.",
            "Suspendida: la memoria del invitado está guardada en su carpeta. Reanudar continúa donde se detuvo. Los ajustes y los discos esperan a que se reanude y se apague, o a que se descarte el estado guardado.",
            "Suspendita: la memoro de la gasto estas konservita en ĝia dosierujo. Daŭrigo reprenas de tie, kie ĝi haltis. Agordoj kaj diskŝanĝoj atendas, ĝis ĝi estos daŭrigita kaj malŝaltita, aŭ la konservita stato forĵetita.",
        ],
    ),
    (
        "The native console opens separately. Shut down the guest from its window.",
        [
            "La console native s'ouvre à part. Éteignez l'invité depuis sa fenêtre.",
            "La consola nativa se abre aparte. Apague el invitado desde su ventana.",
            "La denaska konzolo malfermiĝas aparte. Malŝaltu la gaston el ĝia fenestro.",
        ],
    ),
    (
        "The native console opens separately. Close it to end the session.",
        [
            "La console native s'ouvre à part. Fermez-la pour terminer la session.",
            "La consola nativa se abre aparte. Ciérrela para terminar la sesión.",
            "La denaska konzolo malfermiĝas aparte. Fermu ĝin por fini la seancon.",
        ],
    ),
    (
        "This machine is running in a separate native console.",
        [
            "Cette machine tourne dans une console native à part.",
            "Esta máquina se ejecuta en una consola nativa aparte.",
            "Ĉi tiu maŝino funkcias en aparta denaska konzolo.",
        ],
    ),
    (
        "An earlier disk creation was interrupted. Recover the existing disk to reattach it without starting the machine.",
        [
            "Une création de disque a été interrompue. Récupérez le disque existant pour le rattacher sans démarrer la machine.",
            "Se interrumpió la creación de un disco. Recupere el disco existente para volver a conectarlo sin iniciar la máquina.",
            "Antaŭa kreo de disko estis interrompita. Restarigu la ekzistantan diskon por rekonekti ĝin sen startigi la maŝinon.",
        ],
    ),
    (
        "Optional for this boot only. Selected devices leave the host and become accessible to the guest.",
        [
            "Facultatif, pour ce démarrage seulement. Les périphériques choisis quittent l'ordinateur et deviennent accessibles à l'invité.",
            "Opcional, solo para este arranque. Los dispositivos elegidos dejan el equipo y pasan a ser accesibles para el invitado.",
            "Nedeviga, nur por ĉi tiu startigo. La elektitaj aparatoj forlasas la komputilon kaj fariĝas alireblaj por la gasto.",
        ],
    ),
    ("No devices found.", ["Aucun périphérique trouvé.", "No se encontraron dispositivos.", "Neniu aparato trovita."]),
    (
        "Run these yourself, then choose USB & GPU again. Cubeo does not change host drivers.",
        [
            "Exécutez ces commandes vous-même, puis choisissez de nouveau USB et GPU. Cubeo ne change pas les pilotes de l'ordinateur.",
            "Ejecute estas órdenes usted y vuelva a elegir USB y GPU. Cubeo no cambia los controladores del equipo.",
            "Rulu ĉi tiujn komandojn mem, poste reelektu USB kaj GPU. Cubeo ne ŝanĝas la pelilojn de la komputilo.",
        ],
    ),
    (
        "Running from this disk. Changes are kept.",
        [
            "Tourne sur ce disque. Les changements sont gardés.",
            "En marcha desde este disco. Los cambios se conservan.",
            "Funkcias el ĉi tiu disko. La ŝanĝoj estas konservataj.",
        ],
    ),
    (
        "This host cannot boot a VM with a writable disk yet.",
        [
            "Cet ordinateur ne peut pas encore démarrer une VM avec un disque inscriptible.",
            "Este equipo aún no puede arrancar una máquina virtual con disco escribible.",
            "Ĉi tiu komputilo ankoraŭ ne povas startigi virtualan maŝinon kun skribebla disko.",
        ],
    ),
    (
        "Boot installer uses the attached ISO and writable disk.",
        [
            "Démarrer l'installateur utilise l'ISO joint et un disque inscriptible.",
            "Arrancar el instalador usa la ISO adjunta y un disco escribible.",
            "Startigi la instalilon uzas la alfiksitan ISO-on kaj skribeblan diskon.",
        ],
    ),
    (
        "Start VM boots from this disk and keeps changes.",
        [
            "Démarrer la VM part de ce disque et garde les changements.",
            "Iniciar la máquina arranca desde este disco y conserva los cambios.",
            "Startigi la maŝinon ekas el ĉi tiu disko kaj konservas la ŝanĝojn.",
        ],
    ),
    (
        "Read-only ISO. No writable guest disk or network. Changes are lost at power off.",
        [
            "ISO en lecture seule. Ni disque inscriptible ni réseau. Les changements sont perdus à l'extinction.",
            "ISO de solo lectura. Sin disco escribible ni red. Los cambios se pierden al apagar.",
            "Nurlega ISO. Sen skribebla disko aŭ reto. La ŝanĝoj perdiĝas ĉe malŝalto.",
        ],
    ),
    (
        "Choose an ISO to install a guest or start a live session.",
        [
            "Choisissez un ISO pour installer un invité ou lancer une session live.",
            "Elija una ISO para instalar un invitado o iniciar una sesión en vivo.",
            "Elektu ISO-on por instali gaston aŭ komenci provseancon.",
        ],
    ),
    (
        "Live boot has no writable disk or network. Changes are discarded.",
        [
            "Le démarrage live n'a ni disque inscriptible ni réseau. Les changements sont abandonnés.",
            "El arranque en vivo no tiene disco escribible ni red. Los cambios se descartan.",
            "Prova startigo ne havas skribeblan diskon nek reton. La ŝanĝoj estas forĵetataj.",
        ],
    ),
    ("Preview", ["Aperçu", "Vista previa", "Antaŭrigardo"]),
    ("Persistent storage", ["Stockage persistant", "Almacenamiento persistente", "Daŭra konservejo"]),
    ("Installation", ["Installation", "Instalación", "Instalado"]),
    ("Live session", ["Session live", "Sesión en vivo", "Provseanco"]),
    ("Get started with Cubeo", ["Bien commencer avec Cubeo", "Primeros pasos con Cubeo", "Komencu kun Cubeo"]),
    ("Get started", ["Commencer", "Empezar", "Komenci"]),
    ("Download ISO…", ["Télécharger un ISO…", "Descargar ISO…", "Elŝuti ISO-on…"]),
    (
        "Inspect appliance…",
        ["Inspecter une appliance…", "Inspeccionar un dispositivo virtual…", "Inspekti virtualan aparaton…"],
    ),
    (
        "Add existing machine or disk…",
        [
            "Ajouter une machine ou un disque existant…",
            "Añadir una máquina o un disco existente…",
            "Aldoni ekzistantan maŝinon aŭ diskon…",
        ],
    ),
    ("Disks and media…", ["Disques et supports…", "Discos y medios…", "Diskoj kaj datumportiloj…"]),
    ("Virtual networks…", ["Réseaux virtuels…", "Redes virtuales…", "Virtualaj retoj…"]),
    ("Remote host…", ["Ordinateur distant…", "Equipo remoto…", "Fora komputilo…"]),
    ("Reload library", ["Recharger la bibliothèque", "Recargar la biblioteca", "Reŝargi la bibliotekon"]),
    ("Preferences…", ["Préférences…", "Preferencias…", "Agordoj…"]),
    ("Add existing…", ["Ajouter l'existant…", "Añadir existente…", "Aldoni ekzistantan…"]),
    ("Keyboard shortcuts", ["Raccourcis clavier", "Atajos de teclado", "Klavaraj ŝparvojoj"]),
    ("Check for Updates…", ["Rechercher des mises à jour…", "Buscar actualizaciones…", "Serĉi ĝisdatigojn…"]),
    ("Support bundle…", ["Dossier d'assistance…", "Paquete de soporte…", "Helpopako…"]),
    ("Back", ["Retour", "Atrás", "Reen"]),
    ("Cancel", ["Annuler", "Cancelar", "Nuligi"]),
    (
        "CPU, memory and network changes apply at the next disk boot.",
        [
            "Les changements de processeur, mémoire et réseau s'appliquent au prochain démarrage sur disque.",
            "Los cambios de CPU, memoria y red se aplican en el próximo arranque desde disco.",
            "Ŝanĝoj de procesoro, memoro kaj reto efikas ĉe la sekva startigo de la disko.",
        ],
    ),
    (
        "Default storage and network settings apply for this host.",
        [
            "Les réglages de stockage et de réseau par défaut s'appliquent sur cet ordinateur.",
            "En este equipo se aplican los ajustes predeterminados de almacenamiento y red.",
            "Sur ĉi tiu komputilo validas la defaŭltaj konservejaj kaj retaj agordoj.",
        ],
    ),
    (
        "Off by default. Adds an Intel HD Audio card for playback through PulseAudio or PipeWire at the next disk boot. The microphone stays off unless you turn it on below. Adjust or mute it in the host's volume mixer. Guided installs and live ISO sessions have no sound.",
        [
            "Désactivé par défaut. Ajoute une carte Intel HD Audio qui joue le son par PulseAudio ou PipeWire au prochain démarrage sur disque. Le micro reste coupé sauf si vous l'activez ci-dessous. Réglez ou coupez le son dans le mélangeur de l'ordinateur. Les installations guidées et les sessions live n'ont pas de son.",
            "Desactivado por defecto. Añade una tarjeta Intel HD Audio que reproduce por PulseAudio o PipeWire en el próximo arranque desde disco. El micrófono sigue apagado salvo que lo active abajo. Ajuste o silencie el sonido en el mezclador del equipo. Las instalaciones guiadas y las sesiones en vivo no tienen sonido.",
            "Defaŭlte malŝaltita. Aldonas karton Intel HD Audio por ludado per PulseAudio aŭ PipeWire ĉe la sekva startigo de la disko. La mikrofono restas malŝaltita, krom se vi ŝaltas ĝin sube. Agordu aŭ silentigu ĝin en la laŭtecmiksilo de la komputilo. Gvidataj instaloj kaj provseancoj ne havas sonon.",
        ],
    ),
    (
        "Off by default. Log file keeps what the guest writes to its first serial port in the VM's folder, up to 2 MiB, shown from the troubleshooting log page. Socket gives one program at a time a private Unix socket in the VM's folder, such as the console's serial terminal or cubeo-cli serial-send; cubeo-cli serial-socket prints its path for others. It keeps the same log of what the guest writes. Nothing listens on the network. Serial output can contain anything the guest prints, including passwords. Applies at the next start from disk, never during guided setup.",
        [
            "Désactivé par défaut. Fichier journal garde dans le dossier de la VM ce que l'invité écrit sur son premier port série, jusqu'à 2 Mio, visible dans le journal de dépannage. Socket donne à un programme à la fois une socket Unix privée dans le dossier de la VM, comme le terminal série de la console ou cubeo-cli serial-send ; cubeo-cli serial-socket affiche son chemin pour les autres. Le même journal est gardé. Rien n'écoute sur le réseau. La sortie série peut contenir tout ce que l'invité affiche, mots de passe compris. S'applique au prochain démarrage sur disque, jamais pendant une installation guidée.",
            "Desactivado por defecto. Archivo de registro guarda en la carpeta de la máquina lo que el invitado escribe en su primer puerto serie, hasta 2 MiB, visible en el registro de diagnóstico. Socket ofrece a un programa cada vez un socket Unix privado en la carpeta de la máquina, como el terminal serie de la consola o cubeo-cli serial-send; cubeo-cli serial-socket muestra su ruta para otros. Guarda el mismo registro. Nada escucha en la red. La salida serie puede contener todo lo que el invitado imprima, incluidas contraseñas. Se aplica en el próximo arranque desde disco, nunca durante la instalación guiada.",
            "Defaŭlte malŝaltita. Protokola dosiero konservas en la dosierujo de la maŝino tion, kion la gasto skribas al sia unua seria pordo, ĝis 2 MiB, videblan en la diagnoza protokolo. Soklo donas al unu programo samtempe privatan Unix-soklon en tiu dosierujo, ekzemple al la seria terminalo de la konzolo aŭ al cubeo-cli serial-send; cubeo-cli serial-socket montras ĝian vojon al aliaj. La sama protokolo estas konservata. Nenio aŭskultas en la reto. La seria eligo povas enhavi ĉion, kion la gasto presas, inkluzive pasvortojn. Efikas ĉe la sekva startigo de la disko, neniam dum gvidata instalado.",
        ],
    ),
    (
        "Off by default. Applies at the next start from disk. Its keys stay unencrypted in the machine folder and move to Trash with the disk. While it is on, snapshots and exports are refused, and a clone starts with a new, empty TPM.",
        [
            "Désactivé par défaut. S'applique au prochain démarrage sur disque. Ses clés restent non chiffrées dans le dossier de la machine et partent à la corbeille avec le disque. Tant qu'il est actif, les instantanés et les exports sont refusés, et un clone démarre avec un TPM neuf et vide.",
            "Desactivado por defecto. Se aplica en el próximo arranque desde disco. Sus claves quedan sin cifrar en la carpeta de la máquina y van a la papelera con el disco. Mientras está activo se rechazan las instantáneas y las exportaciones, y un clon empieza con un TPM nuevo y vacío.",
            "Defaŭlte malŝaltita. Efikas ĉe la sekva startigo de la disko. Ĝiaj ŝlosiloj restas neĉifritaj en la dosierujo de la maŝino kaj iras al la rubujo kun la disko. Dum ĝi estas ŝaltita, momentfotoj kaj eksportoj estas rifuzataj, kaj klono komencas kun nova, malplena TPM.",
        ],
    ),
    (
        "That page saves on its own. Changes made here are kept, unsaved, until you come back.",
        [
            "Cette page s'enregistre d'elle-même. Les changements faits ici sont gardés, non enregistrés, jusqu'à votre retour.",
            "Esa página se guarda sola. Los cambios hechos aquí se conservan, sin guardar, hasta que vuelva.",
            "Tiu paĝo konservas sin mem. La ĉi tieaj ŝanĝoj restas, nekonservitaj, ĝis vi revenos.",
        ],
    ),
    (
        "Machines with the same group name are listed under one heading. Type a new name to start a group. Group, notes and favorite only organize the list and never touch the disk.",
        [
            "Les machines d'un même groupe sont listées sous un même titre. Tapez un nouveau nom pour créer un groupe. Groupe, notes et favori n'organisent que la liste et ne touchent jamais au disque.",
            "Las máquinas con el mismo nombre de grupo se listan bajo un mismo título. Escriba un nombre nuevo para crear un grupo. Grupo, notas y favorito solo organizan la lista y nunca tocan el disco.",
            "Maŝinoj kun la sama gruponomo estas listigitaj sub unu titolo. Tajpu novan nomon por krei grupon. Grupo, notoj kaj ŝatata nur ordigas la liston kaj neniam tuŝas la diskon.",
        ],
    ),
    (
        "Power off ends a QEMU disk session when the guest resets. Installer restarts are unchanged.",
        [
            "Éteindre met fin à une session disque QEMU quand l'invité redémarre. Les redémarrages d'installateur ne changent pas.",
            "Apagar termina una sesión de disco QEMU cuando el invitado se reinicia. Los reinicios del instalador no cambian.",
            "Malŝalto finas diskan QEMU-seancon, kiam la gasto restartas. Restartoj de la instalilo ne ŝanĝiĝas.",
        ],
    ),
    (
        "Default keeps the menu available. This does not change the boot device order.",
        [
            "Par défaut le menu reste disponible. Cela ne change pas l'ordre des périphériques de démarrage.",
            "Por defecto el menú sigue disponible. No cambia el orden de arranque de los dispositivos.",
            "Defaŭlte la menuo restas disponebla. Tio ne ŝanĝas la ordon de startigaj aparatoj.",
        ],
    ),
    (
        "Off by default. When the Cubeo desktop opens, powered-off machines with this setting start from disk in the background, one after another, and the status line names them. Nothing starts before you log in or while Cubeo is closed: there is no system service. To start them without the desktop, run cubeo-cli autostart from your own login script.",
        [
            "Désactivé par défaut. Quand Cubeo s'ouvre, les machines éteintes ayant ce réglage démarrent de leur disque en arrière-plan, l'une après l'autre, et la ligne d'état les nomme. Rien ne démarre avant votre connexion ni quand Cubeo est fermé : il n'y a pas de service système. Pour les démarrer sans l'interface, lancez cubeo-cli autostart depuis votre propre script de connexion.",
            "Desactivado por defecto. Al abrirse Cubeo, las máquinas apagadas con este ajuste arrancan desde disco en segundo plano, una tras otra, y la línea de estado las nombra. Nada arranca antes de iniciar sesión ni con Cubeo cerrado: no hay servicio del sistema. Para iniciarlas sin la interfaz, ejecute cubeo-cli autostart desde su propio script de inicio de sesión.",
            "Defaŭlte malŝaltita. Kiam Cubeo malfermiĝas, malŝaltitaj maŝinoj kun ĉi tiu agordo startas fone el disko, unu post alia, kaj la statlinio nomas ilin. Nenio startas antaŭ via ensaluto nek dum Cubeo estas fermita: ne ekzistas sistema servo. Por startigi ilin sen la fasado, rulu cubeo-cli autostart el via propra ensaluta skripto.",
        ],
    ),
    (
        "Off by default: closing the window while this machine's console is open asks whether to keep it running or cut power. With this on, the guest keeps running in the background without the question.",
        [
            "Désactivé par défaut : fermer la fenêtre pendant que la console de cette machine est ouverte demande s'il faut la laisser tourner ou couper le courant. Activé, l'invité continue en arrière-plan sans poser la question.",
            "Desactivado por defecto: cerrar la ventana con la consola de esta máquina abierta pregunta si dejarla en marcha o cortar la corriente. Activado, el invitado sigue en segundo plano sin preguntar.",
            "Defaŭlte malŝaltita: fermi la fenestron dum la konzolo de ĉi tiu maŝino estas malfermita demandas, ĉu lasi ĝin funkcii aŭ tranĉi la kurenton. Ŝaltite, la gasto daŭre funkcias fone sen demando.",
        ],
    ),
    (
        "New and imported machines share both ways automatically; others start with all off. The two directions allow the console's Devices commands, and without the automatic box text moves only when you choose one of them. With it ticked, while the console is shown, text you copy on this computer can be pasted in the guest and text copied in the guest replaces this computer's clipboard, in each direction allowed above. The guest must run spice-vdagent, otherwise nothing is shared. Text only, up to 64 KiB. The automatic box needs a direction allowed; on its own it is not kept. The choices apply after the next disk boot.",
        [
            "Les machines neuves et importées partagent automatiquement dans les deux sens ; les autres ont tout désactivé. Les deux sens autorisent les commandes Périphériques de la console, et sans la case automatique le texte ne passe que quand vous en choisissez une. Cochée, pendant que la console est affichée, le texte copié sur cet ordinateur peut être collé dans l'invité et le texte copié dans l'invité remplace le presse-papiers, dans chaque sens autorisé ci-dessus. L'invité doit faire tourner spice-vdagent, sinon rien n'est partagé. Texte seulement, jusqu'à 64 Kio. La case automatique demande un sens autorisé. Les choix s'appliquent après le prochain démarrage sur disque.",
            "Las máquinas nuevas e importadas comparten automáticamente en ambos sentidos; las demás empiezan sin nada. Los dos sentidos permiten las órdenes Dispositivos de la consola, y sin la casilla automática el texto solo pasa cuando elige una. Marcada, mientras se muestra la consola, el texto copiado en este equipo puede pegarse en el invitado y el texto copiado en el invitado sustituye el portapapeles, en cada sentido permitido arriba. El invitado debe ejecutar spice-vdagent; si no, no se comparte nada. Solo texto, hasta 64 KiB. La casilla automática requiere un sentido permitido. Los cambios se aplican tras el próximo arranque desde disco.",
            "Novaj kaj importitaj maŝinoj kunhavigas aŭtomate ambaŭdirekte; la aliaj komencas sen kunhavigo. La du direktoj permesas la komandojn Aparatoj de la konzolo, kaj sen la aŭtomata marko teksto moviĝas nur, kiam vi elektas unu el ili. Markite, dum la konzolo estas montrata, teksto kopiita sur ĉi tiu komputilo povas esti algluita en la gasto kaj teksto kopiita en la gasto anstataŭas la tondujon, en ĉiu supre permesita direkto. La gasto devas ruli spice-vdagent, alie nenio estas kunhavigata. Nur teksto, ĝis 64 KiB. La aŭtomata marko bezonas permesitan direkton. La elektoj efikas post la sekva startigo de la disko.",
        ],
    ),
    (
        "Off by default. While the guest runs in Cubeo's console after the next disk boot, macOS keeps this Mac's clipboard and the guest's in step by itself, in both directions. Everything you copy on this Mac is offered to the guest, and what the guest copies replaces your clipboard. macOS cannot limit this to one direction or to a size. The guest must run spice-vdagent, otherwise nothing is shared.",
        [
            "Désactivé par défaut. Pendant que l'invité tourne dans la console de Cubeo après le prochain démarrage sur disque, macOS synchronise de lui-même le presse-papiers de ce Mac et de l'invité, dans les deux sens. Tout ce que vous copiez sur ce Mac est proposé à l'invité, et ce que l'invité copie remplace votre presse-papiers. macOS ne permet pas de le limiter à un sens ou à une taille. L'invité doit faire tourner spice-vdagent, sinon rien n'est partagé.",
            "Desactivado por defecto. Mientras el invitado se ejecuta en la consola de Cubeo tras el próximo arranque desde disco, macOS mantiene sincronizados el portapapeles de este Mac y el del invitado, en ambos sentidos. Todo lo que copie en este Mac se ofrece al invitado, y lo que copie el invitado sustituye su portapapeles. macOS no permite limitarlo a un sentido ni a un tamaño. El invitado debe ejecutar spice-vdagent; si no, no se comparte nada.",
            "Defaŭlte malŝaltita. Dum la gasto funkcias en la konzolo de Cubeo post la sekva startigo de la disko, macOS mem tenas la tondujojn de ĉi tiu Mac kaj de la gasto samaj, ambaŭdirekte. Ĉio, kion vi kopias sur ĉi tiu Mac, estas proponata al la gasto, kaj tio, kion la gasto kopias, anstataŭas vian tondujon. macOS ne povas limigi tion al unu direkto aŭ grando. La gasto devas ruli spice-vdagent, alie nenio estas kunhavigata.",
        ],
    ),
    (
        "Off by default. At the next disk boot the console's Devices menu can lower the running guest's memory to as little as a quarter, 256 MiB at least, and give it back. The guest needs the virtio balloon driver, which Linux includes; a guest without it keeps all its memory.",
        [
            "Désactivé par défaut. Au prochain démarrage sur disque, le menu Périphériques de la console peut réduire la mémoire de l'invité en marche jusqu'au quart, 256 Mio au minimum, puis la rendre. L'invité a besoin du pilote virtio balloon, inclus dans Linux ; sans lui, il garde toute sa mémoire.",
            "Desactivado por defecto. En el próximo arranque desde disco, el menú Dispositivos de la consola puede reducir la memoria del invitado en marcha hasta una cuarta parte, 256 MiB como mínimo, y devolverla. El invitado necesita el controlador virtio balloon, que Linux incluye; sin él conserva toda su memoria.",
            "Defaŭlte malŝaltita. Ĉe la sekva startigo de la disko, la menuo Aparatoj de la konzolo povas malpliigi la memoron de la funkcianta gasto ĝis kvarono, almenaŭ 256 MiB, kaj redoni ĝin. La gasto bezonas la pelilon virtio balloon, kiun Linukso inkluzivas; sen ĝi la gasto konservas la tutan memoron.",
        ],
    ),
    (
        "What the guest's hardware clock reads at the next start from disk. UTC suits Linux guests. Windows guests expect host local time. When a paused guest is resumed, Cubeo sets its clock from this computer if the guest runs qemu-guest-agent, and says so when it does not. A host sleep is not detected: run cubeo-cli sync-time afterwards.",
        [
            "Ce que lit l'horloge matérielle de l'invité au prochain démarrage sur disque. UTC convient aux invités Linux. Windows attend l'heure locale. Quand un invité en pause reprend, Cubeo règle son horloge sur cet ordinateur s'il fait tourner qemu-guest-agent, et le dit sinon. Une mise en veille de l'ordinateur n'est pas détectée : lancez ensuite cubeo-cli sync-time.",
            "Lo que lee el reloj de hardware del invitado en el próximo arranque desde disco. UTC va bien con Linux. Windows espera la hora local. Al reanudar un invitado en pausa, Cubeo pone su reloj en hora con este equipo si ejecuta qemu-guest-agent, y lo indica si no. No se detecta la suspensión del equipo: ejecute después cubeo-cli sync-time.",
            "Tio, kion legas la aparatara horloĝo de la gasto ĉe la sekva startigo de la disko. UTC taŭgas por Linuksaj gastoj. Windows atendas lokan tempon. Kiam paŭzigita gasto daŭras, Cubeo agordas ĝian horloĝon laŭ ĉi tiu komputilo, se ĝi rulas qemu-guest-agent, kaj diras, se ne. Dormo de la komputilo ne estas detektata: poste rulu cubeo-cli sync-time.",
        ],
    ),
    (
        "Off by default. A start is refused when the memory above exceeds what this computer has available, because the computer would swap or the kernel would stop programs.",
        [
            "Désactivé par défaut. Un démarrage est refusé quand la mémoire ci-dessus dépasse ce que l'ordinateur a de libre, car il se mettrait à utiliser l'échange ou le noyau arrêterait des programmes.",
            "Desactivado por defecto. Se rechaza el arranque cuando la memoria indicada supera la disponible, porque el equipo usaría intercambio o el núcleo detendría programas.",
            "Defaŭlte malŝaltita. Startigo estas rifuzata, kiam la supra memoro superas la disponeblan, ĉar la komputilo komencus uzi permutmemoron aŭ la kerno haltigus programojn.",
        ],
    ),
    (
        "Standard VGA is the compatible choice for guests without a VirtIO display driver. Resize guest to window needs VirtIO. Automatic gives 64-bit guests VirtIO and 32-bit guests Standard VGA. VirtIO 3D draws the guest's OpenGL, and Vulkan with the second 3D choice, on a GPU of this computer. The setting applies at the next start.",
        [
            "VGA standard est le choix compatible pour les invités sans pilote d'affichage VirtIO. Adapter l'invité à la fenêtre demande VirtIO. Automatique donne VirtIO aux invités 64 bits et VGA standard aux 32 bits. VirtIO 3D dessine l'OpenGL de l'invité, et Vulkan avec le second choix 3D, sur un GPU de cet ordinateur. S'applique au prochain démarrage.",
            "VGA estándar es la opción compatible para invitados sin controlador de pantalla VirtIO. Ajustar el invitado a la ventana requiere VirtIO. Automático da VirtIO a los invitados de 64 bits y VGA estándar a los de 32. VirtIO 3D dibuja el OpenGL del invitado, y Vulkan con la segunda opción 3D, en una GPU de este equipo. Se aplica en el próximo arranque.",
            "Norma VGA estas la kongrua elekto por gastoj sen ekrana pelilo VirtIO. Adapti la gaston al la fenestro bezonas VirtIO. Aŭtomata donas VirtIO al 64-bitaj gastoj kaj norman VGA al 32-bitaj. VirtIO 3D desegnas la OpenGL de la gasto, kaj Vulkan per la dua 3D-elekto, per grafika procesoro de ĉi tiu komputilo. Efikas ĉe la sekva startigo.",
        ],
    ),
    (
        "A second monitor needs a 64-bit guest on the VirtIO adapter with a VirtIO display driver, such as a Linux desktop. It applies at the next start from disk. The console shows one monitor at a time: choose View → Monitor 2. The pointer lands correctly while the guest keeps monitor 2 to the right of monitor 1, which is where a Linux desktop puts it. Guided installs, starts from the installer disc and live ISO sessions have one monitor.",
        [
            "Un second écran demande un invité 64 bits sur l'adaptateur VirtIO avec un pilote d'affichage VirtIO, comme un bureau Linux. S'applique au prochain démarrage sur disque. La console montre un écran à la fois : choisissez Affichage, Écran 2. Le pointeur tombe juste tant que l'invité garde l'écran 2 à droite de l'écran 1, comme le fait un bureau Linux. Les installations guidées, les démarrages sur disque d'installation et les sessions live n'ont qu'un écran.",
            "Un segundo monitor requiere un invitado de 64 bits en el adaptador VirtIO con un controlador de pantalla VirtIO, como un escritorio Linux. Se aplica en el próximo arranque desde disco. La consola muestra un monitor cada vez: elija Ver, Monitor 2. El puntero cae bien mientras el invitado mantenga el monitor 2 a la derecha del 1, como hace un escritorio Linux. Las instalaciones guiadas, los arranques desde el disco instalador y las sesiones en vivo tienen un solo monitor.",
            "Dua ekrano bezonas 64-bitan gaston sur la adaptilo VirtIO kun ekrana pelilo VirtIO, ekzemple Linuksan labortablon. Efikas ĉe la sekva startigo de la disko. La konzolo montras unu ekranon samtempe: elektu Vido, Ekrano 2. La montrilo trafas ĝuste, dum la gasto tenas ekranon 2 dekstre de ekrano 1, kiel faras Linuksa labortablo. Gvidataj instaloj, startoj el la instala disko kaj provseancoj havas unu ekranon.",
        ],
    ),
    (
        "The adapter and the monitors are offered here for QEMU guests on Linux x86-64. Hyper-V and Virtualization.framework guests get their own display and ignore both. For a QEMU guest on this computer, set the adapter with cubeo-cli edit --display.",
        [
            "L'adaptateur et les écrans sont proposés ici pour les invités QEMU sur Linux x86-64. Les invités Hyper-V et Virtualization.framework ont leur propre affichage et ignorent les deux. Pour un invité QEMU sur cet ordinateur, réglez l'adaptateur avec cubeo-cli edit --display.",
            "El adaptador y los monitores se ofrecen aquí para invitados QEMU en Linux x86-64. Los invitados de Hyper-V y Virtualization.framework tienen su propia pantalla e ignoran ambos. Para un invitado QEMU en este equipo, ajuste el adaptador con cubeo-cli edit --display.",
            "La adaptilo kaj la ekranoj estas proponataj ĉi tie por QEMU-gastoj sur Linukso x86-64. Gastoj de Hyper-V kaj Virtualization.framework ricevas propran ekranon kaj ignoras ambaŭ. Por QEMU-gasto sur ĉi tiu komputilo, agordu la adaptilon per cubeo-cli edit --display.",
        ],
    ),
    (
        "3D gives the guest close access to this computer's GPU: use it only for guests you trust. A Linux guest needs Mesa's virgl driver for OpenGL and its Venus driver for Vulkan, which current desktop distributions include. Windows has no driver for it, so Windows guests are refused. Saving a 3D guest's state to disk is not expected to work.",
        [
            "La 3D donne à l'invité un accès étroit au GPU de cet ordinateur : réservez-la aux invités de confiance. Un invité Linux a besoin du pilote virgl de Mesa pour OpenGL et de son pilote Venus pour Vulkan, inclus dans les distributions actuelles. Windows n'a pas de pilote, les invités Windows sont donc refusés. Enregistrer l'état d'un invité 3D sur disque n'est pas censé fonctionner.",
            "El 3D da al invitado un acceso estrecho a la GPU de este equipo: úselo solo con invitados de confianza. Un invitado Linux necesita el controlador virgl de Mesa para OpenGL y Venus para Vulkan, incluidos en las distribuciones actuales. Windows no tiene controlador, así que se rechazan los invitados Windows. No se espera que guardar en disco el estado de un invitado 3D funcione.",
            "3D donas al la gasto proksiman aliron al la grafika procesoro de ĉi tiu komputilo: uzu ĝin nur por fidindaj gastoj. Linuksa gasto bezonas la pelilon virgl de Mesa por OpenGL kaj ĝian pelilon Venus por Vulkan, inkluzivitajn en nunaj distribuoj. Windows ne havas pelilon, do Windows-gastoj estas rifuzataj. Konservi la staton de 3D-gasto al disko verŝajne ne funkcias.",
        ],
    ),
    (
        "This setting takes effect on the next disk boot. Live ISO sessions are offline.",
        [
            "Ce réglage prend effet au prochain démarrage sur disque. Les sessions live sont hors ligne.",
            "Este ajuste se aplica en el próximo arranque desde disco. Las sesiones en vivo están sin conexión.",
            "Ĉi tiu agordo efikas ĉe la sekva startigo de la disko. Provseancoj estas senretaj.",
        ],
    ),
    (
        "NAT attaches the guest to the Hyper-V Default Switch. Port forwarding is not available on Windows: this computer reaches the guest at the guest's own address.",
        [
            "Le NAT rattache l'invité au commutateur par défaut d'Hyper-V. La redirection de ports n'existe pas sous Windows : cet ordinateur joint l'invité à sa propre adresse.",
            "NAT conecta el invitado al conmutador predeterminado de Hyper-V. En Windows no hay reenvío de puertos: este equipo llega al invitado por su propia dirección.",
            "NAT konektas la gaston al la defaŭlta komutilo de Hyper-V. Porda plusendo ne disponeblas en Windows: ĉi tiu komputilo atingas la gaston per ĝia propra adreso.",
        ],
    ),
    (
        "Guests on this host run offline. The saved configuration is unchanged.",
        [
            "Les invités de cet ordinateur tournent hors ligne. La configuration enregistrée est inchangée.",
            "Los invitados de este equipo funcionan sin conexión. La configuración guardada no cambia.",
            "Gastoj sur ĉi tiu komputilo funkcias senrete. La konservita agordo ne ŝanĝiĝas.",
        ],
    ),
    (
        "On by default, except for guests labelled DOS, OS/2, ReactOS or a Windows before 10: they have no agent and ask for a driver for the channel's device. Guest details, sending and fetching files, time sync and guest commands need the channel and qemu-guest-agent running in the guest. It applies at the next start from disk and moves the machine's other devices by one slot, which an installed system notices. A machine that shares its clipboard keeps the channel's controller.",
        [
            "Activé par défaut, sauf pour les invités étiquetés DOS, OS/2, ReactOS ou un Windows antérieur au 10 : ils n'ont pas d'agent et demandent un pilote pour le périphérique du canal. Les détails de l'invité, l'envoi et la récupération de fichiers, la mise à l'heure et les commandes demandent le canal et qemu-guest-agent dans l'invité. S'applique au prochain démarrage sur disque et déplace les autres périphériques d'un emplacement, ce qu'un système installé remarque. Une machine qui partage son presse-papiers garde le contrôleur du canal.",
            "Activado por defecto, salvo en invitados etiquetados DOS, OS/2, ReactOS o un Windows anterior al 10: no tienen agente y piden un controlador para el dispositivo del canal. Los detalles del invitado, el envío y la recogida de archivos, la hora y las órdenes necesitan el canal y qemu-guest-agent en el invitado. Se aplica en el próximo arranque desde disco y desplaza los demás dispositivos una ranura, algo que un sistema instalado nota. Una máquina que comparte su portapapeles conserva el controlador del canal.",
            "Defaŭlte ŝaltita, krom por gastoj etikeditaj DOS, OS/2, ReactOS aŭ Windows antaŭ 10: ili ne havas agenton kaj petas pelilon por la aparato de la kanalo. Detaloj pri la gasto, sendado kaj prenado de dosieroj, horsinkronigo kaj komandoj bezonas la kanalon kaj qemu-guest-agent en la gasto. Efikas ĉe la sekva startigo de la disko kaj ŝovas la aliajn aparatojn je unu ingo, kion instalita sistemo rimarkas. Maŝino, kiu kunhavigas sian tondujon, konservas la regilon de la kanalo.",
        ],
    ),
    (
        "On for new machines. A VirtIO device on PCI slot 4 gives the guest random numbers from this computer, so it need not wait for its own when it starts. A guest without its driver ignores it. It applies at the next start from disk, and turning it on in a machine saved without it can move devices that have no fixed slot by one, which an installed system notices.",
        [
            "Activé pour les nouvelles machines. Un périphérique VirtIO sur l'emplacement PCI 4 donne à l'invité des nombres aléatoires de cet ordinateur, il n'a donc pas à attendre les siens au démarrage. Sans pilote, l'invité l'ignore. S'applique au prochain démarrage sur disque ; l'activer sur une machine enregistrée sans lui peut déplacer d'un cran les périphériques sans emplacement fixe, ce qu'un système installé remarque.",
            "Activado en las máquinas nuevas. Un dispositivo VirtIO en la ranura PCI 4 da al invitado números aleatorios de este equipo, así no espera los suyos al arrancar. Sin controlador, el invitado lo ignora. Se aplica en el próximo arranque desde disco; activarlo en una máquina guardada sin él puede desplazar una ranura los dispositivos sin posición fija, algo que un sistema instalado nota.",
            "Ŝaltita por novaj maŝinoj. VirtIO-aparato sur PCI-ingo 4 donas al la gasto hazardajn nombrojn de ĉi tiu komputilo, do ĝi ne devas atendi la siajn ĉe startigo. Gasto sen la pelilo ignoras ĝin. Efikas ĉe la sekva startigo de la disko; ŝalti ĝin en maŝino konservita sen ĝi povas ŝovi aparatojn sen fiksa ingo je unu, kion instalita sistemo rimarkas.",
        ],
    ),
    (
        "An empty disk the guest partitions and formats itself. Adding or removing one happens at once, while the machine is powered off. Removing a disk deletes its file for good and requires deleting snapshots that include it first. A 64-bit machine takes 3 data disks, and a 32-bit machine or one with an IDE disk controller takes 1. Offline snapshots cover attached data disks; clones and appliance exports do not.",
        [
            "Un disque vide que l'invité partitionne et formate lui-même. L'ajout ou le retrait est immédiat, machine éteinte. Retirer un disque supprime son fichier pour de bon et demande de supprimer d'abord les instantanés qui le contiennent. Une machine 64 bits prend 3 disques de données ; une machine 32 bits ou à contrôleur IDE en prend 1. Les instantanés hors ligne couvrent les disques de données ; les clones et les exports d'appliance non.",
            "Un disco vacío que el invitado particiona y formatea. Añadir o quitar uno es inmediato, con la máquina apagada. Quitar un disco borra su archivo para siempre y requiere borrar antes las instantáneas que lo incluyen. Una máquina de 64 bits admite 3 discos de datos; una de 32 bits o con controlador IDE, 1. Las instantáneas sin conexión incluyen los discos de datos; los clones y las exportaciones no.",
            "Malplena disko, kiun la gasto mem dispartigas kaj formatas. Aldono aŭ forigo okazas tuj, dum la maŝino estas malŝaltita. Forigi diskon definitive forigas ĝian dosieron kaj postulas unue forigi la momentfotojn, kiuj enhavas ĝin. 64-bita maŝino akceptas 3 datumdiskojn; 32-bita aŭ kun IDE-regilo akceptas 1. Senretaj momentfotoj kovras la datumdiskojn; klonoj kaj eksportoj ne.",
        ],
    ),
    (
        "SATA by default. IDE gives a 64-bit guest the legacy PC that 32-bit guests always have, for systems that look for their disk and CD on IDE ports only, such as TempleOS. It leaves room for 1 data disk. VirtIO block and NVMe put the disk and data disks on PCI slots 5 to 8 of an x86-64 guest, which then needs a driver for them, and leave the CD on SATA. A choice applies at the next start. A system installed on one controller may not start on another.",
        [
            "SATA par défaut. IDE donne à un invité 64 bits l'ancien PC des invités 32 bits, pour les systèmes qui ne cherchent disque et CD que sur des ports IDE, comme TempleOS. Il laisse la place d'un disque de données. VirtIO bloc et NVMe placent les disques sur les emplacements PCI 5 à 8 d'un invité x86-64, qui a alors besoin d'un pilote, et laissent le CD en SATA. S'applique au prochain démarrage. Un système installé sur un contrôleur peut ne pas démarrer sur un autre.",
            "SATA por defecto. IDE da a un invitado de 64 bits el PC antiguo de los de 32, para sistemas que solo buscan disco y CD en puertos IDE, como TempleOS. Deja sitio para 1 disco de datos. VirtIO y NVMe ponen los discos en las ranuras PCI 5 a 8 de un invitado x86-64, que necesita entonces un controlador, y dejan el CD en SATA. Se aplica en el próximo arranque. Un sistema instalado en un controlador puede no arrancar en otro.",
            "Defaŭlte SATA. IDE donas al 64-bita gasto la malnovan komputilon de 32-bitaj gastoj, por sistemoj, kiuj serĉas diskon kaj KD-on nur sur IDE-pordoj, ekzemple TempleOS. Restas loko por 1 datumdisko. VirtIO kaj NVMe metas la diskojn sur PCI-ingojn 5 ĝis 8 de x86-64-gasto, kiu tiam bezonas pelilon, kaj lasas la KD-on sur SATA. Efikas ĉe la sekva startigo. Sistemo instalita sur unu regilo eble ne startas sur alia.",
        ],
    ),
    (
        "An Arm64 machine has its disks on VirtIO block, or on NVMe for Windows, so it has no disk controller choice.",
        [
            "Une machine Arm64 a ses disques en VirtIO bloc, ou en NVMe pour Windows : pas de choix de contrôleur.",
            "Una máquina Arm64 tiene sus discos en VirtIO, o en NVMe para Windows: no hay elección de controlador.",
            "Arm64-maŝino havas siajn diskojn sur VirtIO, aŭ sur NVMe por Windows: ne estas elekto de regilo.",
        ],
    ),
    (
        "A 32-bit machine always has its disk and CD on IDE ports, so it has no disk controller choice.",
        [
            "Une machine 32 bits a toujours son disque et son CD sur des ports IDE : pas de choix de contrôleur.",
            "Una máquina de 32 bits tiene siempre disco y CD en puertos IDE: no hay elección de controlador.",
            "32-bita maŝino ĉiam havas diskon kaj KD-on sur IDE-pordoj: ne estas elekto de regilo.",
        ],
    ),
    (
        "Data disks and the floppy drive are offered once this machine has a disk.",
        [
            "Les disques de données et le lecteur de disquette sont proposés une fois que la machine a un disque.",
            "Los discos de datos y la disquetera se ofrecen cuando la máquina tiene disco.",
            "Datumdiskoj kaj disketilo estas proponataj, kiam la maŝino havas diskon.",
        ],
    ),
    (
        "Data disks are offered once this machine has a disk.",
        [
            "Les disques de données sont proposés une fois que la machine a un disque.",
            "Los discos de datos se ofrecen cuando la máquina tiene disco.",
            "Datumdiskoj estas proponataj, kiam la maŝino havas diskon.",
        ],
    ),
    (
        "The disk controller choice is offered for QEMU disk guests.",
        [
            "Le choix du contrôleur de disque est proposé pour les invités à disque QEMU.",
            "La elección del controlador de disco se ofrece para invitados con disco QEMU.",
            "La elekto de disko-regilo estas proponata por gastoj kun QEMU-disko.",
        ],
    ),
    (
        "Drive A: for installers and boot disks that come on floppies. A raw image of a standard size, from 160 KB to 2.88 MB. Write-protected unless you allow writing. It applies when you save and is remembered on this computer. A floppy in the drive boots before the disk, so remove it when the installer is done. While the guest runs, change or eject the disk from the console's Devices menu.",
        [
            "Lecteur A: pour les installateurs et disques d'amorçage sur disquettes. Une image brute de taille standard, de 160 Ko à 2,88 Mo. Protégée en écriture sauf autorisation. S'applique à l'enregistrement et est mémorisée sur cet ordinateur. Une disquette dans le lecteur démarre avant le disque : retirez-la une fois l'installation finie. Pendant que l'invité tourne, changez ou éjectez-la depuis le menu Périphériques de la console.",
            "Unidad A: para instaladores y discos de arranque en disquete. Una imagen en bruto de tamaño estándar, de 160 KB a 2,88 MB. Protegida contra escritura salvo que la permita. Se aplica al guardar y se recuerda en este equipo. Un disquete en la unidad arranca antes que el disco: quítelo al terminar la instalación. Con el invitado en marcha, cambie o expulse el disco desde el menú Dispositivos de la consola.",
            "Diskingo A: por instaliloj kaj startdiskoj sur disketoj. Kruda bildo de norma grando, de 160 KB ĝis 2,88 MB. Skribprotektita, krom se vi permesas skribadon. Efikas ĉe konservo kaj estas memorata sur ĉi tiu komputilo. Disketo en la diskingo startas antaŭ la disko: forigu ĝin post la instalado. Dum la gasto funkcias, ŝanĝu aŭ elĵetu ĝin per la menuo Aparatoj de la konzolo.",
        ],
    ),
    (
        "Secure Boot needs UEFI firmware on a 64-bit machine with a disk controller other than IDE.",
        [
            "Le démarrage sécurisé demande un micrologiciel UEFI sur une machine 64 bits avec un contrôleur de disque autre qu'IDE.",
            "El arranque seguro requiere firmware UEFI en una máquina de 64 bits con un controlador de disco distinto de IDE.",
            "Sekura startigo bezonas UEFI-mikroprogramaron sur 64-bita maŝino kun disko-regilo alia ol IDE.",
        ],
    ),
    (
        "Architecture and firmware are fixed for the attached virtual disk.",
        [
            "L'architecture et le micrologiciel sont fixés pour le disque virtuel joint.",
            "La arquitectura y el firmware quedan fijados para el disco virtual conectado.",
            "La arkitekturo kaj mikroprogramaro estas fiksitaj por la alfiksita virtuala disko.",
        ],
    ),
    (
        "Intel e1000 by default. AMD PCnet is for DOS and other systems from before about 2001, which have no e1000 driver. It applies at the next start from disk. Guided Ubuntu setup prepares the network for the e1000 only.",
        [
            "Intel e1000 par défaut. AMD PCnet est destiné à DOS et aux systèmes d'avant 2001 environ, sans pilote e1000. S'applique au prochain démarrage sur disque. L'installation guidée d'Ubuntu ne prépare le réseau que pour l'e1000.",
            "Intel e1000 por defecto. AMD PCnet es para DOS y sistemas anteriores a 2001 aproximadamente, sin controlador e1000. Se aplica en el próximo arranque desde disco. La instalación guiada de Ubuntu solo prepara la red para la e1000.",
            "Defaŭlte Intel e1000. AMD PCnet estas por DOS kaj sistemoj de antaŭ ĉirkaŭ 2001, kiuj ne havas e1000-pelilon. Efikas ĉe la sekva startigo de la disko. La gvidata instalado de Ubuntu preparas la reton nur por e1000.",
        ],
    ),
    (
        "0 is off. Otherwise QEMU holds this adapter's packets in both directions and releases them together every so many milliseconds, up to 1000. A reply from another computer takes between one and two intervals longer, and transfers slow down sharply. This is not a fixed latency, a bandwidth limit or packet loss.",
        [
            "0 désactive. Sinon QEMU retient les paquets de cet adaptateur dans les deux sens et les relâche ensemble toutes les tant de millisecondes, jusqu'à 1000. La réponse d'un autre ordinateur met entre un et deux intervalles de plus, et les transferts ralentissent beaucoup. Ce n'est ni une latence fixe, ni une limite de débit, ni une perte de paquets.",
            "0 lo desactiva. Si no, QEMU retiene los paquetes de este adaptador en ambos sentidos y los suelta juntos cada tantos milisegundos, hasta 1000. Una respuesta de otro equipo tarda entre uno y dos intervalos más, y las transferencias se ralentizan mucho. No es una latencia fija, ni un límite de ancho de banda, ni pérdida de paquetes.",
            "0 malŝaltas. Alie QEMU retenas la pakaĵojn de ĉi tiu adaptilo ambaŭdirekte kaj ellasas ilin kune ĉiun tiom da milisekundoj, ĝis 1000. Respondo de alia komputilo daŭras unu ĝis du intervalojn pli longe, kaj transigoj multe malrapidiĝas. Tio ne estas fiksa prokrasto, rapidlimo aŭ perdo de pakaĵoj.",
        ],
    ),
    (
        "Choose what the guest joins. A Bridged guest without one does not start.",
        [
            "Choisissez ce que l'invité rejoint. Un invité en mode pont sans pont ne démarre pas.",
            "Elija a qué se une el invitado. Un invitado puenteado sin puente no arranca.",
            "Elektu, al kio la gasto aliĝas. Pontita gasto sen ponto ne startas.",
        ],
    ),
    (
        "No named virtual networks exist in this library yet. Open File → Virtual networks… to create one.",
        [
            "Aucun réseau virtuel nommé dans cette bibliothèque. Ouvrez Fichier, Réseaux virtuels… pour en créer un.",
            "Todavía no hay redes virtuales con nombre en esta biblioteca. Abra Archivo, Redes virtuales… para crear una.",
            "Ankoraŭ ne estas nomitaj virtualaj retoj en ĉi tiu biblioteko. Malfermu Dosiero, Virtualaj retoj… por krei unu.",
        ],
    ),
    (
        "Choose a named virtual network. A guest set to Named network without one does not start.",
        [
            "Choisissez un réseau virtuel nommé. Un invité réglé sur Réseau nommé sans en avoir un ne démarre pas.",
            "Elija una red virtual con nombre. Un invitado en Red con nombre sin ninguna no arranca.",
            "Elektu nomitan virtualan reton. Gasto agordita al Nomita reto sen reto ne startas.",
        ],
    ),
    ("Memory management", ["Gestion de la mémoire", "Gestión de memoria", "Mastrumado de memoro"]),
    ("Virtual networks", ["Réseaux virtuels", "Redes virtuales", "Virtualaj retoj"]),
    ("Render node", ["Nœud de rendu", "Nodo de renderizado", "Bildiga nodo"]),
    ("Data disk", ["Disque de données", "Disco de datos", "Datumdisko"]),
    ("Guest OS", ["Système invité", "Sistema invitado", "Gasta operaciumo"]),
    ("Nested virtualization", ["Virtualisation imbriquée", "Virtualización anidada", "Ingita virtualigo"]),
    ("Network", ["Réseau", "Red", "Reto"]),
    ("Bridge", ["Pont", "Puente", "Ponto"]),
    ("Virtual network", ["Réseau virtuel", "Red virtual", "Virtuala reto"]),
    ("Serial port", ["Port série", "Puerto serie", "Seria pordo"]),
    ("This machine gets", ["Cette machine reçoit", "Esta máquina recibe", "Ĉi tiu maŝino ricevas"]),
    ("Saved adapter", ["Adaptateur enregistré", "Adaptador guardado", "Konservita adaptilo"]),
    ("Saved monitors", ["Écrans enregistrés", "Monitores guardados", "Konservitaj ekranoj"]),
    ("OpenGL", ["OpenGL", "OpenGL", "OpenGL"]),
    ("Vulkan", ["Vulkan", "Vulkan", "Vulkan"]),
    ("Saved render node", ["Nœud de rendu enregistré", "Nodo de renderizado guardado", "Konservita bildiga nodo"]),
    ("Renderer", ["Moteur de rendu", "Renderizador", "Bildigilo"]),
    ("Saved network", ["Réseau enregistré", "Red guardada", "Konservita reto"]),
    (
        "Saved random number generator",
        ["Générateur aléatoire enregistré", "Generador aleatorio guardado", "Konservita hazardgenerilo"],
    ),
    ("Saved GPU partition", ["Partition GPU enregistrée", "Partición de GPU guardada", "Konservita GPU-dispartigo"]),
    ("Partitionable GPU", ["GPU partitionnable", "GPU particionable", "Dispartigebla GPU"]),
    ("Saved TPM", ["TPM enregistré", "TPM guardado", "Konservita TPM"]),
    ("Saved Secure Boot", ["Démarrage sécurisé enregistré", "Arranque seguro guardado", "Konservita sekura startigo"]),
    ("Used", ["Utilisé", "Usado", "Uzata"]),
    ("Disc", ["Disque optique", "Disco óptico", "Optika disko"]),
    ("Disk", ["Disque", "Disco", "Disko"]),
    ("Architecture", ["Architecture", "Arquitectura", "Arkitekturo"]),
    ("Firmware", ["Micrologiciel", "Firmware", "Mikroprogramaro"]),
    ("Cores per socket", ["Cœurs par socket", "Núcleos por zócalo", "Kernoj po ingo"]),
    ("Disk capacity", ["Capacité du disque", "Capacidad del disco", "Kapacito de la disko"]),
    ("Group", ["Groupe", "Grupo", "Grupo"]),
    ("New disk (GiB)", ["Nouveau disque (Gio)", "Disco nuevo (GiB)", "Nova disko (GiB)"]),
    ("Name", ["Nom", "Nombre", "Nomo"]),
    ("Virtual CPUs", ["Processeurs virtuels", "CPU virtuales", "Virtualaj procesoroj"]),
    ("Memory (MiB)", ["Mémoire (Mio)", "Memoria (MiB)", "Memoro (MiB)"]),
    ("Sockets", ["Sockets", "Zócalos", "Procesoringoj"]),
    ("Planned disk (GiB)", ["Disque prévu (Gio)", "Disco previsto (GiB)", "Planita disko (GiB)"]),
    ("Disk capacity (GiB)", ["Capacité du disque (Gio)", "Capacidad del disco (GiB)", "Kapacito de la disko (GiB)"]),
    ("Hold packets (ms)", ["Retenir les paquets (ms)", "Retener paquetes (ms)", "Reteni pakaĵojn (ms)"]),
    ("macOS from Apple", ["macOS d'Apple", "macOS de Apple", "macOS de Apple"]),
    ("Automatic", ["Automatique", "Automático", "Aŭtomata"]),
    ("Keep", ["Garder", "Conservar", "Konservi"]),
    ("Add data disk", ["Ajouter un disque de données", "Añadir disco de datos", "Aldoni datumdiskon"]),
    (
        "Keep running when the Cubeo window closes",
        [
            "Continuer quand la fenêtre Cubeo se ferme",
            "Seguir en marcha al cerrar la ventana de Cubeo",
            "Daŭre funkcii, kiam la fenestro de Cubeo fermiĝas",
        ],
    ),
    (
        "Allow sending host clipboard text to the guest",
        [
            "Autoriser l'envoi du presse-papiers vers l'invité",
            "Permitir enviar el portapapeles al invitado",
            "Permesi sendi la tondujon al la gasto",
        ],
    ),
    (
        "Allow copying guest clipboard text to the host",
        [
            "Autoriser la copie du presse-papiers de l'invité",
            "Permitir copiar el portapapeles del invitado",
            "Permesi kopii la tondujon de la gasto",
        ],
    ),
    (
        "Keep the clipboards in step automatically",
        [
            "Synchroniser les presse-papiers automatiquement",
            "Sincronizar los portapapeles automáticamente",
            "Aŭtomate sinkronigi la tondujojn",
        ],
    ),
    (
        "Share the clipboard with the guest",
        [
            "Partager le presse-papiers avec l'invité",
            "Compartir el portapapeles con el invitado",
            "Kunhavigi la tondujon kun la gasto",
        ],
    ),
    (
        "Allow starting without enough free host memory",
        [
            "Autoriser le démarrage sans assez de mémoire libre",
            "Permitir arrancar sin suficiente memoria libre",
            "Permesi startigon sen sufiĉa libera memoro",
        ],
    ),
    (
        "Add the guest agent channel",
        [
            "Ajouter le canal de l'agent invité",
            "Añadir el canal del agente invitado",
            "Aldoni la kanalon de la gasta agento",
        ],
    ),
    (
        "Add a random number generator",
        [
            "Ajouter un générateur de nombres aléatoires",
            "Añadir un generador de números aleatorios",
            "Aldoni generilon de hazardaj nombroj",
        ],
    ),
    (
        "Give the guest a partition of this computer's GPU",
        [
            "Donner à l'invité une partition du GPU de cet ordinateur",
            "Dar al invitado una partición de la GPU de este equipo",
            "Doni al la gasto parton de la GPU de ĉi tiu komputilo",
        ],
    ),
    (
        "Let the guest write to this image",
        [
            "Laisser l'invité écrire sur cette image",
            "Permitir que el invitado escriba en esta imagen",
            "Permesi al la gasto skribi en ĉi tiun bildon",
        ],
    ),
    (
        "Replace this machine's UEFI variables file",
        [
            "Remplacer le fichier de variables UEFI de cette machine",
            "Sustituir el archivo de variables UEFI de esta máquina",
            "Anstataŭigi la dosieron de UEFI-variabloj de ĉi tiu maŝino",
        ],
    ),
    ("Install command", ["Commande d'installation", "Orden de instalación", "Instala komando"]),
    (
        "Delete this disk and everything on it?",
        [
            "Supprimer ce disque et tout son contenu ?",
            "¿Borrar este disco y todo su contenido?",
            "Ĉu forigi ĉi tiun diskon kaj ĉion en ĝi?",
        ],
    ),
    ("This computer", ["Cet ordinateur", "Este equipo", "Ĉi tiu komputilo"]),
    ("Components", ["Composants", "Componentes", "Komponantoj"]),
    ("Source code", ["Code source", "Código fuente", "Fontkodo"]),
    ("Licence texts", ["Textes des licences", "Textos de las licencias", "Tekstoj de la permesiloj"]),
    ("QEMU path", ["Chemin de QEMU", "Ruta de QEMU", "Vojo de QEMU"]),
    (
        "In use: no QEMU was found.",
        ["Utilisé : aucun QEMU trouvé.", "En uso: no se encontró QEMU.", "Uzata: neniu QEMU trovita."],
    ),
    ("Source code offer", ["Offre du code source", "Oferta del código fuente", "Oferto de la fontkodo"]),
    (
        "Support bundle contents",
        ["Contenu du dossier d'assistance", "Contenido del paquete de soporte", "Enhavo de la helpopako"],
    ),
    (
        "Based on BoxCraft, under the MIT or Apache 2.0 licence.",
        [
            "Basé sur BoxCraft, sous licence MIT ou Apache 2.0.",
            "Basado en BoxCraft, bajo licencia MIT o Apache 2.0.",
            "Bazita sur BoxCraft, laŭ la permesilo MIT aŭ Apache 2.0.",
        ],
    ),
    ("Microphone shared", ["Micro partagé", "Micrófono compartido", "Mikrofono kunhavigata"]),
    (
        "Connecting to the display…",
        ["Connexion à l'affichage…", "Conectando con la pantalla…", "Konektado al la ekrano…"],
    ),
    (
        "Cancellation requested. Waiting for the current step.",
        [
            "Annulation demandée. En attente de l'étape en cours.",
            "Cancelación solicitada. Esperando el paso actual.",
            "Nuligo petita. Atendado de la nuna paŝo.",
        ],
    ),
    (
        "Start with a letter. Use up to 64 letters, numbers, spaces, dots, dashes or underscores.",
        [
            "Commencez par une lettre. Jusqu'à 64 lettres, chiffres, espaces, points, tirets ou soulignés.",
            "Empiece con una letra. Hasta 64 letras, números, espacios, puntos, guiones o guiones bajos.",
            "Komencu per litero. Ĝis 64 literoj, ciferoj, spacoj, punktoj, strekoj aŭ substrekoj.",
        ],
    ),
    (
        "The snapshot records the current state and becomes its parent. Start with a letter. Use up to 64 letters, numbers, spaces, dots, dashes or underscores.",
        [
            "L'instantané enregistre l'état actuel et en devient le parent. Commencez par une lettre. Jusqu'à 64 lettres, chiffres, espaces, points, tirets ou soulignés.",
            "La instantánea guarda el estado actual y pasa a ser su origen. Empiece con una letra. Hasta 64 letras, números, espacios, puntos, guiones o guiones bajos.",
            "La momentfoto registras la nunan staton kaj fariĝas ĝia gepatro. Komencu per litero. Ĝis 64 literoj, ciferoj, spacoj, punktoj, strekoj aŭ substrekoj.",
        ],
    ),
    (
        "When on, Cubeo saves the powered-off disk before each start from disk, named “Auto” with the date and time in UTC, and deletes the oldest automatic snapshots beyond the number kept. Snapshots you create or rename are never deleted. If space is low or the snapshot fails, the guest still starts and the troubleshooting log says why. Nothing is saved while the guest runs. Change this while the guest is powered off.",
        [
            "Activé, Cubeo enregistre le disque éteint avant chaque démarrage sur disque, nommé « Auto » avec la date et l'heure UTC, et supprime les plus anciens instantanés automatiques au-delà du nombre gardé. Ceux que vous créez ou renommez ne sont jamais supprimés. Si la place manque ou que l'instantané échoue, l'invité démarre quand même et le journal dit pourquoi. Rien n'est enregistré pendant que l'invité tourne. Modifiez ceci invité éteint.",
            "Activado, Cubeo guarda el disco apagado antes de cada arranque desde disco, con el nombre « Auto » y la fecha y hora en UTC, y borra las instantáneas automáticas más antiguas que excedan el número conservado. Las que usted crea o renombra nunca se borran. Si falta espacio o la instantánea falla, el invitado arranca igual y el registro dice por qué. No se guarda nada con el invitado en marcha. Cambie esto con el invitado apagado.",
            "Ŝaltite, Cubeo konservas la malŝaltitan diskon antaŭ ĉiu startigo el disko, nomitan « Auto » kun dato kaj horo en UTC, kaj forigas la plej malnovajn aŭtomatajn momentfotojn super la konservata nombro. Tiuj, kiujn vi kreas aŭ renomas, neniam estas forigitaj. Se mankas spaco aŭ la momentfoto malsukcesas, la gasto tamen startas kaj la protokolo diras kial. Nenio estas konservata dum la gasto funkcias. Ŝanĝu tion, dum la gasto estas malŝaltita.",
        ],
    ),
    (
        "No snapshots yet.",
        ["Aucun instantané pour l'instant.", "Todavía no hay instantáneas.", "Ankoraŭ neniu momentfoto."],
    ),
    (
        "Each snapshot sits below the one it was taken from, and “Current state” below the snapshot it is based on. Restoring a snapshot replaces the current state: the current state is discarded unless you snapshot it first.",
        [
            "Chaque instantané se place sous celui dont il est issu, et « État actuel » sous celui sur lequel il repose. Restaurer remplace l'état actuel : il est abandonné si vous n'en faites pas d'abord un instantané.",
            "Cada instantánea queda bajo aquella de la que partió, y « Estado actual » bajo aquella en la que se basa. Restaurar sustituye el estado actual: se descarta si no toma antes una instantánea.",
            "Ĉiu momentfoto staras sub tiu, el kiu ĝi estis farita, kaj « Nuna stato » sub tiu, sur kiu ĝi baziĝas. Restarigo anstataŭas la nunan staton: ĝi estas forĵetita, se vi ne unue faras momentfoton.",
        ],
    ),
    (
        "The guest has written nothing to its serial port yet.",
        [
            "L'invité n'a encore rien écrit sur son port série.",
            "El invitado aún no ha escrito nada en su puerto serie.",
            "La gasto ankoraŭ skribis nenion al sia seria pordo.",
        ],
    ),
    (
        "Nothing recorded yet. Entries appear after the next start.",
        [
            "Rien d'enregistré pour l'instant. Les entrées apparaissent après le prochain démarrage.",
            "Todavía no hay nada registrado. Las entradas aparecen tras el próximo arranque.",
            "Ankoraŭ nenio registrita. Eroj aperas post la sekva startigo.",
        ],
    ),
    ("No captures yet.", ["Aucune capture pour l'instant.", "Todavía no hay capturas.", "Ankoraŭ neniu ekrankopio."]),
    ("Reading the capture…", ["Lecture de la capture…", "Leyendo la captura…", "Legado de la ekrankopio…"]),
    (
        "Copy the current disk and machine settings. Snapshots and port forwarding rules stay with the original.",
        [
            "Copie le disque actuel et les réglages de la machine. Les instantanés et les règles de redirection restent sur l'original.",
            "Copia el disco actual y los ajustes de la máquina. Las instantáneas y las reglas de reenvío quedan en la original.",
            "Kopias la nunan diskon kaj la agordojn de la maŝino. Momentfotoj kaj plusendaj reguloj restas ĉe la originalo.",
        ],
    ),
    (
        "The copy receives a new machine ID. Guest accounts, passwords and hostnames are copied with the disk.",
        [
            "La copie reçoit un nouvel identifiant. Les comptes, mots de passe et noms d'hôte de l'invité sont copiés avec le disque.",
            "La copia recibe un identificador nuevo. Las cuentas, contraseñas y nombres de equipo del invitado se copian con el disco.",
            "La kopio ricevas novan identigilon. Kontoj, pasvortoj kaj komputilaj nomoj de la gasto estas kopiataj kun la disko.",
        ],
    ),
    (
        "Choose a name that isn’t already in your library.",
        [
            "Choisissez un nom absent de votre bibliothèque.",
            "Elija un nombre que no esté ya en su biblioteca.",
            "Elektu nomon, kiu ankoraŭ ne estas en via biblioteko.",
        ],
    ),
    ("Rename snapshot", ["Renommer l'instantané", "Renombrar instantánea", "Renomi momentfoton"]),
    ("Create", ["Créer", "Crear", "Krei"]),
    ("Restore", ["Restaurer", "Restaurar", "Restarigi"]),
    ("Rename", ["Renommer", "Renombrar", "Renomi"]),
    ("Delete", ["Supprimer", "Borrar", "Forigi"]),
    ("Create full clone", ["Créer un clone complet", "Crear clon completo", "Krei plenan klonon"]),
    (
        "Select a row to see where it is and what can be done with it.",
        [
            "Sélectionnez une ligne pour voir où il est et ce qu'on peut en faire.",
            "Seleccione una fila para ver dónde está y qué se puede hacer con él.",
            "Elektu linion por vidi, kie ĝi estas kaj kion oni povas fari kun ĝi.",
        ],
    ),
    ("Choose for a machine", ["Choisir pour une machine", "Elegir para una máquina", "Elekti por maŝino"]),
    (
        "Make this disk a machine again?",
        [
            "Refaire une machine avec ce disque ?",
            "¿Volver a hacer una máquina con este disco?",
            "Ĉu refari maŝinon el ĉi tiu disko?",
        ],
    ),
    ("Path", ["Chemin", "Ruta", "Vojo"]),
    (
        "Large disks can take a few minutes. The source files will not be changed.",
        [
            "Les grands disques peuvent prendre quelques minutes. Les fichiers d'origine ne seront pas modifiés.",
            "Los discos grandes pueden tardar unos minutos. Los archivos de origen no se modifican.",
            "Grandaj diskoj povas daŭri kelkajn minutojn. La fontaj dosieroj ne estos ŝanĝitaj.",
        ],
    ),
    (
        "Read from the file only: nothing was started, mounted, copied or changed. An import copies the disk into a new QEMU disk in your library and leaves the source as it is.",
        [
            "Lu depuis le fichier seulement : rien n'a été démarré, monté, copié ou modifié. Un import copie le disque dans un nouveau disque QEMU de votre bibliothèque et laisse la source en l'état.",
            "Leído solo del archivo: no se ha arrancado, montado, copiado ni cambiado nada. Una importación copia el disco a un nuevo disco QEMU de su biblioteca y deja el origen como está.",
            "Legita nur el la dosiero: nenio estis startigita, muntita, kopiita aŭ ŝanĝita. Importo kopias la diskon en novan QEMU-diskon de via biblioteko kaj lasas la fonton senŝanĝa.",
        ],
    ),
    (
        "The managed disk capacity rounds up to a whole GiB.",
        [
            "La capacité du disque géré est arrondie au Gio supérieur.",
            "La capacidad del disco gestionado se redondea al GiB superior.",
            "La kapacito de la mastrumata disko estas rondigita supren al plena GiB.",
        ],
    ),
    ("UEFI variables", ["Variables UEFI", "Variables UEFI", "UEFI-variabloj"]),
    (
        "Disk snapshots to preserve",
        [
            "Instantanés de disque à conserver",
            "Instantáneas de disco que se conservan",
            "Konservotaj diskaj momentfotoj",
        ],
    ),
    (
        "Choose the firmware the disk was installed with. The other will not find its boot loader.",
        [
            "Choisissez le micrologiciel avec lequel le disque a été installé. L'autre ne trouvera pas son chargeur de démarrage.",
            "Elija el firmware con el que se instaló el disco. El otro no encontrará su cargador de arranque.",
            "Elektu la mikroprogramaron, per kiu la disko estis instalita. La alia ne trovos ĝian startŝargilon.",
        ],
    ),
    (
        "Optional. On Arm64 the label chooses the disk devices: one that starts with Windows gets an NVMe disk and a USB disc drive, which Windows has drivers for, and any other gets VirtIO.",
        [
            "Facultatif. Sur Arm64 l'étiquette choisit les périphériques disque : un nom commençant par Windows reçoit un disque NVMe et un lecteur USB, pour lesquels Windows a des pilotes, les autres reçoivent VirtIO.",
            "Opcional. En Arm64 la etiqueta elige los dispositivos de disco: una que empieza por Windows recibe un disco NVMe y una unidad USB, para los que Windows tiene controladores, y las demás VirtIO.",
            "Nedeviga. Sur Arm64 la etikedo elektas la diskajn aparatojn: tiu, kiu komenciĝas per Windows, ricevas NVMe-diskon kaj USB-diskingon, por kiuj Windows havas pelilojn, kaj la aliaj ricevas VirtIO.",
        ],
    ),
    (
        "End or detach the running session before importing.",
        [
            "Terminez ou détachez la session en cours avant d'importer.",
            "Termine o separe la sesión en curso antes de importar.",
            "Finu aŭ malligu la funkciantan seancon antaŭ ol importi.",
        ],
    ),
    ("Found", ["Trouvé", "Encontrado", "Trovita"]),
    ("What an import does", ["Ce que fait un import", "Qué hace una importación", "Kion faras importo"]),
    ("Import a copy", ["Importer une copie", "Importar una copia", "Importi kopion"]),
    ("Also not carried over", ["Également non repris", "Tampoco se traslada", "Ankaŭ ne transprenata"]),
    ("Import", ["Importer", "Importar", "Importi"]),
    (
        "Import disk checkpoints with fresh firmware variables",
        [
            "Importer les points de disque avec des variables de micrologiciel neuves",
            "Importar los puntos de disco con variables de firmware nuevas",
            "Importi diskajn kontrolpunktojn kun freŝaj variabloj de mikroprogramaro",
        ],
    ),
    (
        "Copying the virtual disk…",
        ["Copie du disque virtuel…", "Copiando el disco virtual…", "Kopiado de la virtuala disko…"],
    ),
    (
        "UEFI boot entries, enrolled firmware keys and TPM state are not imported. Every imported snapshot will start with fresh QEMU firmware variables. You may need to repair the boot loader or provide a recovery key.",
        [
            "Les entrées de démarrage UEFI, les clés de micrologiciel et l'état du TPM ne sont pas importés. Chaque instantané importé démarrera avec des variables de micrologiciel neuves. Il faudra peut-être réparer le chargeur de démarrage ou fournir une clé de récupération.",
            "No se importan las entradas de arranque UEFI, las claves de firmware ni el estado del TPM. Cada instantánea importada arrancará con variables de firmware nuevas. Puede que haya que reparar el cargador de arranque o dar una clave de recuperación.",
            "UEFI-startaj eroj, enskribitaj ŝlosiloj kaj la stato de TPM ne estas importataj. Ĉiu importita momentfoto startos kun freŝaj variabloj de mikroprogramaro. Eble necesos ripari la startŝargilon aŭ doni rehavan ŝlosilon.",
        ],
    ),
    (
        "For every machine and library you use on this computer. A machine's own choices are in its Settings. A change is saved as you make it.",
        [
            "Pour toutes les machines et bibliothèques que vous utilisez sur cet ordinateur. Les choix propres à une machine sont dans ses Réglages. Un changement est enregistré aussitôt.",
            "Para todas las máquinas y bibliotecas que usa en este equipo. Las opciones de cada máquina están en sus Ajustes. Cada cambio se guarda al hacerlo.",
            "Por ĉiuj maŝinoj kaj bibliotekoj, kiujn vi uzas sur ĉi tiu komputilo. La propraj elektoj de maŝino estas en ĝiaj Agordoj. Ŝanĝo estas konservata tuj.",
        ],
    ),
    (
        "Update checks and self-updates are disabled in Cubeo Nightly so it never reads or changes stable update pins.",
        [
            "La recherche de mises à jour et la mise à jour automatique sont désactivées dans Cubeo Nightly, pour qu'il ne lise ni ne change les versions stables épinglées.",
            "La búsqueda de actualizaciones y la actualización automática están desactivadas en Cubeo Nightly para que nunca lea ni cambie las versiones estables fijadas.",
            "Serĉado de ĝisdatigoj kaj memĝisdatigo estas malŝaltitaj en Cubeo Nightly, por ke ĝi neniam legu aŭ ŝanĝu la fiksitajn stabilajn versiojn.",
        ],
    ),
    (
        "Off by default: Cubeo contacts no service unless you ask. With this on, every start asks GitHub for the newest release and says nothing unless there is one. Help → Check for Updates… works either way.",
        [
            "Désactivé par défaut : Cubeo ne contacte aucun service sans que vous le demandiez. Activé, chaque démarrage demande à GitHub la dernière version et ne dit rien s'il n'y en a pas. Aide, Rechercher des mises à jour… fonctionne dans les deux cas.",
            "Desactivado por defecto: Cubeo no contacta con ningún servicio si no se lo pide. Activado, cada inicio pregunta a GitHub por la última versión y no dice nada si no la hay. Ayuda, Buscar actualizaciones… funciona en ambos casos.",
            "Defaŭlte malŝaltita: Cubeo kontaktas neniun servon sen via peto. Ŝaltite, ĉe ĉiu startigo ĝi demandas GitHub pri la plej nova versio kaj diras nenion, se ne estas. Helpo, Serĉi ĝisdatigojn… funkcias ambaŭkaze.",
        ],
    ),
    (
        "The library is the file that lists your machines. Their disks are kept in the folder beside it. Another library opens the next time Cubeo starts, and cubeo-cli uses it too unless --library names one. Nothing is moved or copied.",
        [
            "La bibliothèque est le fichier qui liste vos machines. Leurs disques sont dans le dossier à côté. Une autre bibliothèque s'ouvre au prochain démarrage de Cubeo, et cubeo-cli l'utilise aussi sauf si --library en désigne une. Rien n'est déplacé ni copié.",
            "La biblioteca es el archivo que lista sus máquinas. Sus discos están en la carpeta de al lado. Otra biblioteca se abre la próxima vez que arranque Cubeo, y cubeo-cli también la usa salvo que --library indique otra. No se mueve ni se copia nada.",
            "La biblioteko estas la dosiero, kiu listigas viajn maŝinojn. Iliaj diskoj estas en la apuda dosierujo. Alia biblioteko malfermiĝas ĉe la sekva startigo de Cubeo, kaj ankaŭ cubeo-cli uzas ĝin, krom se --library nomas alian. Nenio estas movita aŭ kopiita.",
        ],
    ),
    (
        "These preferences are not saved: this window keeps them only while it is open.",
        [
            "Ces préférences ne sont pas enregistrées : cette fenêtre ne les garde que tant qu'elle est ouverte.",
            "Estas preferencias no se guardan: esta ventana solo las conserva mientras está abierta.",
            "Ĉi tiuj agordoj ne estas konservitaj: la fenestro tenas ilin nur dum ĝi estas malfermita.",
        ],
    ),
    (
        "Also used for a machine made with no installer. A recognised installer suggests its own hardware, and you can change all of it before the machine is created.",
        [
            "Sert aussi pour une machine créée sans installateur. Un installateur reconnu propose son propre matériel, et vous pouvez tout changer avant la création.",
            "También se usa para una máquina hecha sin instalador. Un instalador reconocido propone su hardware, y puede cambiarlo todo antes de crearla.",
            "Uzata ankaŭ por maŝino farita sen instalilo. Rekonita instalilo proponas propran aparataron, kaj vi povas ŝanĝi ĉion antaŭ la kreo.",
        ],
    ),
    (
        "On this computer every guest runs inside the window, so closing it always asks before a guest loses power.",
        [
            "Sur cet ordinateur chaque invité tourne dans la fenêtre : la fermer demande donc toujours avant qu'un invité perde le courant.",
            "En este equipo cada invitado se ejecuta dentro de la ventana, así que al cerrarla siempre se pregunta antes de cortarle la corriente.",
            "Sur ĉi tiu komputilo ĉiu gasto funkcias en la fenestro, do fermi ĝin ĉiam demandas antaŭ ol gasto perdas kurenton.",
        ],
    ),
    (
        "On by default. Both lose the guest's unsaved work, and a power cut can damage its disk. Removing a machine, discarding a saved state and closing the window always ask.",
        [
            "Activé par défaut. Les deux font perdre le travail non enregistré de l'invité, et une coupure peut abîmer son disque. Retirer une machine, abandonner un état enregistré et fermer la fenêtre demandent toujours.",
            "Activado por defecto. Ambos pierden el trabajo sin guardar del invitado, y un corte puede dañar su disco. Quitar una máquina, descartar un estado guardado y cerrar la ventana siempre preguntan.",
            "Defaŭlte ŝaltita. Ambaŭ perdigas la nekonservitan laboron de la gasto, kaj kurenttranĉo povas difekti ĝian diskon. Forigi maŝinon, forĵeti konservitan staton kaj fermi la fenestron ĉiam demandas.",
        ],
    ),
    ("Open now", ["Ouverte maintenant", "Abierta ahora", "Nun malfermita"]),
    ("At the next start", ["Au prochain démarrage", "En el próximo inicio", "Ĉe la sekva startigo"]),
    (
        "Restore defaults…",
        ["Rétablir les valeurs par défaut…", "Restablecer valores predeterminados…", "Restarigi defaŭltojn…"],
    ),
    (
        "Open another library…",
        ["Ouvrir une autre bibliothèque…", "Abrir otra biblioteca…", "Malfermi alian bibliotekon…"],
    ),
    ("New library…", ["Nouvelle bibliothèque…", "Nueva biblioteca…", "Nova biblioteko…"]),
    (
        "Use the default library",
        ["Utiliser la bibliothèque par défaut", "Usar la biblioteca predeterminada", "Uzi la defaŭltan bibliotekon"],
    ),
    (
        "Check for updates when Cubeo starts",
        [
            "Rechercher des mises à jour au démarrage de Cubeo",
            "Buscar actualizaciones al iniciar Cubeo",
            "Serĉi ĝisdatigojn, kiam Cubeo startas",
        ],
    ),
    (
        "Click the guest display to send it input",
        [
            "Cliquer sur l'affichage de l'invité pour lui envoyer la saisie",
            "Hacer clic en la pantalla del invitado para enviarle la entrada",
            "Alklaku la gastan ekranon por sendi al ĝi la enigon",
        ],
    ),
    (
        "Ask before resetting a guest",
        [
            "Demander avant de réinitialiser un invité",
            "Preguntar antes de reiniciar un invitado",
            "Demandi antaŭ ol restarigi gaston",
        ],
    ),
    (
        "Ask before cutting a guest's power",
        [
            "Demander avant de couper le courant d'un invité",
            "Preguntar antes de cortar la corriente a un invitado",
            "Demandi antaŭ ol tranĉi la kurenton de gasto",
        ],
    ),
    (
        "Put every preference back to its default?",
        [
            "Remettre toutes les préférences par défaut ?",
            "¿Restablecer todas las preferencias?",
            "Ĉu reagordi ĉiujn preferojn al defaŭlto?",
        ],
    ),
    (
        "Find an installer for your virtual machine.",
        [
            "Trouvez un installateur pour votre machine virtuelle.",
            "Encuentre un instalador para su máquina virtual.",
            "Trovu instalilon por via virtuala maŝino.",
        ],
    ),
    (
        "No matching installers. Change the search or the filters.",
        [
            "Aucun installateur ne correspond. Changez la recherche ou les filtres.",
            "Ningún instalador coincide. Cambie la búsqueda o los filtros.",
            "Neniu instalilo kongruas. Ŝanĝu la serĉon aŭ la filtrilojn.",
        ],
    ),
    ("Filters", ["Filtres", "Filtros", "Filtriloj"]),
    ("Previous page", ["Page précédente", "Página anterior", "Antaŭa paĝo"]),
    ("Next page", ["Page suivante", "Página siguiente", "Sekva paĝo"]),
    ("No machines attached.", ["Aucune machine rattachée.", "Ninguna máquina conectada.", "Neniu maŝino ligita."]),
    ("Attached machines:", ["Machines rattachées :", "Máquinas conectadas:", "Ligitaj maŝinoj:"]),
    (
        "This removes the network definition from this library and cannot be undone.",
        [
            "Ceci retire la définition du réseau de cette bibliothèque, sans retour possible.",
            "Esto elimina la definición de la red de esta biblioteca y no se puede deshacer.",
            "Tio forigas la difinon de la reto el ĉi tiu biblioteko kaj ne povas esti malfarita.",
        ],
    ),
    ("Edit", ["Modifier", "Editar", "Redakti"]),
    ("Delete…", ["Supprimer…", "Borrar…", "Forigi…"]),
    ("Cancel edit", ["Annuler la modification", "Cancelar la edición", "Nuligi la redakton"]),
    ("Mode", ["Mode", "Modo", "Reĝimo"]),
    (
        "Only this computer can reach the guest through these ports. Live ISO and guided setup never use them.",
        [
            "Seul cet ordinateur peut joindre l'invité par ces ports. Les sessions live et l'installation guidée ne les utilisent jamais.",
            "Solo este equipo puede llegar al invitado por estos puertos. Las sesiones en vivo y la instalación guiada nunca los usan.",
            "Nur ĉi tiu komputilo povas atingi la gaston per ĉi tiuj pordoj. Provseancoj kaj gvidata instalado neniam uzas ilin.",
        ],
    ),
    (
        "Each protocol needs a unique host port. For example, forward TCP port 2222 to guest port 22 for SSH.",
        [
            "Chaque protocole demande un port d'ordinateur unique. Par exemple, redirigez le port TCP 2222 vers le port 22 de l'invité pour SSH.",
            "Cada protocolo necesita un puerto del equipo único. Por ejemplo, reenvíe el puerto TCP 2222 al puerto 22 del invitado para SSH.",
            "Ĉiu protokolo bezonas unikan pordon de la komputilo. Ekzemple, plusendu la TCP-pordon 2222 al la pordo 22 de la gasto por SSH.",
        ],
    ),
    ("No ports forwarded.", ["Aucun port redirigé.", "Ningún puerto reenviado.", "Neniu pordo plusendata."]),
    ("Add rule", ["Ajouter une règle", "Añadir regla", "Aldoni regulon"]),
    (
        "Rules are inactive. Choose NAT, Host-only or a Named NAT/Isolated network in Settings to enable them on the next disk boot.",
        [
            "Règles inactives. Choisissez NAT, Hôte seul ou un réseau nommé NAT ou isolé dans les Réglages pour les activer au prochain démarrage sur disque.",
            "Reglas inactivas. Elija NAT, Solo anfitrión o una red con nombre NAT o aislada en Ajustes para activarlas en el próximo arranque desde disco.",
            "La reguloj estas neaktivaj. Elektu NAT, Nur gastiganto aŭ nomitan NAT-an aŭ izolitan reton en Agordoj por aktivigi ilin ĉe la sekva startigo de la disko.",
        ],
    ),
    (
        "Removing encryption writes the disk contents to this computer unencrypted.",
        [
            "Retirer le chiffrement écrit le contenu du disque en clair sur cet ordinateur.",
            "Quitar el cifrado escribe el contenido del disco sin cifrar en este equipo.",
            "Forigi la ĉifradon skribas la enhavon de la disko neĉifrita sur ĉi tiu komputilo.",
        ],
    ),
    (
        "Enter the current passphrase above as well. The disk keeps its encryption key. Someone who copied the file earlier and knows the old passphrase can still read that copy.",
        [
            "Saisissez aussi la phrase secrète actuelle ci-dessus. Le disque garde sa clé de chiffrement. Quelqu'un qui a copié le fichier auparavant et connaît l'ancienne phrase peut toujours lire cette copie.",
            "Escriba también arriba la frase de contraseña actual. El disco conserva su clave de cifrado. Quien copió antes el archivo y conoce la frase antigua aún puede leer esa copia.",
            "Enigu supre ankaŭ la nunan pasfrazon. La disko konservas sian ĉifroŝlosilon. Iu, kiu antaŭe kopiis la dosieron kaj scias la malnovan pasfrazon, ankoraŭ povas legi tiun kopion.",
        ],
    ),
    (
        "Large disks take a few minutes. The disk is replaced only after the encrypted copy is verified.",
        [
            "Les grands disques prennent quelques minutes. Le disque n'est remplacé qu'après vérification de la copie chiffrée.",
            "Los discos grandes tardan unos minutos. El disco solo se sustituye tras verificar la copia cifrada.",
            "Grandaj diskoj daŭras kelkajn minutojn. La disko estas anstataŭigita nur post kontrolo de la ĉifrita kopio.",
        ],
    ),
    ("This disk is encrypted", ["Ce disque est chiffré", "Este disco está cifrado", "Ĉi tiu disko estas ĉifrita"]),
    ("Create an encrypted disk", ["Créer un disque chiffré", "Crear un disco cifrado", "Krei ĉifritan diskon"]),
    ("Change passphrase", ["Changer la phrase secrète", "Cambiar la frase de contraseña", "Ŝanĝi la pasfrazon"]),
    (
        "This disk is not encrypted",
        ["Ce disque n'est pas chiffré", "Este disco no está cifrado", "Ĉi tiu disko ne estas ĉifrita"],
    ),
    ("General", ["Général", "General", "Ĝenerala"]),
    ("System", ["Système", "Sistema", "Sistemo"]),
    ("Storage", ["Stockage", "Almacenamiento", "Konservejo"]),
    ("Remote display", ["Affichage distant", "Pantalla remota", "Fora ekrano"]),
    ("Shared folders", ["Dossiers partagés", "Carpetas compartidas", "Komunigitaj dosierujoj"]),
    ("Created", ["Créée", "Creada", "Kreita"]),
    ("Last started", ["Dernier démarrage", "Último arranque", "Lasta startigo"]),
    ("Memory", ["Mémoire", "Memoria", "Memoro"]),
    ("Processors", ["Processeurs", "Procesadores", "Procesoroj"]),
    ("Display", ["Affichage", "Pantalla", "Ekrano"]),
    ("Engine", ["Moteur", "Motor", "Motoro"]),
    ("Microphone", ["Micro", "Micrófono", "Mikrofono"]),
    ("Monitors", ["Écrans", "Monitores", "Ekranoj"]),
    ("Secure Boot", ["Démarrage sécurisé", "Arranque seguro", "Sekura startigo"]),
    ("Optical drive", ["Lecteur optique", "Unidad óptica", "Optika diskingo"]),
    ("Selected ISO", ["ISO choisi", "ISO elegida", "Elektita ISO"]),
    ("Virtual disk", ["Disque virtuel", "Disco virtual", "Virtuala disko"]),
    ("Data disks", ["Disques de données", "Discos de datos", "Datumdiskoj"]),
    ("Disk boot", ["Démarrage du disque", "Arranque desde disco", "Startigo de la disko"]),
    ("Planned mode", ["Mode prévu", "Modo previsto", "Planita reĝimo"]),
    ("This session", ["Cette session", "Esta sesión", "Ĉi tiu seanco"]),
    (
        "Offline   ·   Rules inactive",
        ["Hors ligne   ·   Règles inactives", "Sin conexión   ·   Reglas inactivas", "Senreta   ·   Reguloj neaktivaj"],
    ),
    ("Empty", ["Vide", "Vacía", "Malplena"]),
    ("ISO inserted", ["ISO inséré", "ISO insertada", "ISO enmetita"]),
    ("None", ["Aucun", "Ninguno", "Neniu"]),
    ("Other", ["Autre", "Otro", "Alia"]),
    ("Disconnected", ["Déconnecté", "Desconectado", "Malkonektita"]),
    ("Host only", ["Hôte seul", "Solo anfitrión", "Nur gastiganto"]),
    ("Named network", ["Réseau nommé", "Red con nombre", "Nomita reto"]),
    ("Bridged", ["Pont", "Puente", "Pontita"]),
    ("Shared with guest", ["Partagé avec l'invité", "Compartido con el invitado", "Kunhavigata kun la gasto"]),
    ("Powered off", ["Éteinte", "Apagada", "Malŝaltita"]),
    ("Suspended", ["En veille", "Suspendida", "Suspendita"]),
    ("Paused", ["En pause", "En pausa", "Paŭzita"]),
    ("In background", ["En arrière-plan", "En segundo plano", "Fone"]),
    ("Working", ["En cours", "Trabajando", "Laboranta"]),
    ("Running", ["En marche", "En marcha", "Funkcianta"]),
    ("Start from ISO", ["Démarrer sur l'ISO", "Arrancar desde ISO", "Starti el ISO"]),
    ("Start", ["Démarrer", "Iniciar", "Startigi"]),
    ("Start VM", ["Démarrer la VM", "Iniciar la VM", "Startigi la VM-on"]),
    ("Create disk…", ["Créer un disque…", "Crear disco…", "Krei diskon…"]),
    ("Install OS…", ["Installer un système…", "Instalar sistema…", "Instali operaciumon…"]),
    ("Recover disk", ["Récupérer le disque", "Recuperar disco", "Restarigi diskon"]),
    ("USB & GPU", ["USB et GPU", "USB y GPU", "USB kaj GPU"]),
    ("Clear ISO", ["Retirer l'ISO", "Quitar ISO", "Forigi la ISO-on"]),
    (
        "Discard saved state…",
        ["Abandonner l'état enregistré…", "Descartar estado guardado…", "Forĵeti la konservitan staton…"],
    ),
    ("Remove…", ["Retirer…", "Quitar…", "Forigi…"]),
    ("Resume", ["Reprendre", "Reanudar", "Daŭrigi"]),
    ("Pause", ["Pause", "Pausar", "Paŭzigi"]),
    ("Shut down", ["Éteindre", "Apagar", "Malŝalti"]),
    ("Reset…", ["Réinitialiser…", "Reiniciar…", "Restartigi…"]),
    ("Power off…", ["Couper le courant…", "Cortar la corriente…", "Tranĉi la kurenton…"]),
    ("Detach console", ["Détacher la console", "Separar consola", "Malligi la konzolon"]),
    ("Add a folder…", ["Ajouter un dossier…", "Añadir carpeta…", "Aldoni dosierujon…"]),
    (
        "Change shared folders…",
        ["Modifier les dossiers partagés…", "Cambiar carpetas compartidas…", "Ŝanĝi komunigitajn dosierujojn…"],
    ),
    ("Host passthrough", ["Processeur de l'ordinateur", "Procesador del equipo", "Procesoro de la komputilo"]),
    ("No group", ["Aucun groupe", "Sin grupo", "Neniu grupo"]),
    (
        "What this machine is for",
        ["À quoi sert cette machine", "Para qué sirve esta máquina", "Por kio servas ĉi tiu maŝino"],
    ),
    ("Network card", ["Carte réseau", "Tarjeta de red", "Retkarto"]),
    ("NAT", ["NAT", "NAT", "NAT"]),
    ("Host-only", ["Hôte seul", "Solo anfitrión", "Nur gastiganto"]),
    ("Internal", ["Interne", "Interna", "Interna"]),
    (
        "Disconnected: the guest has no network adapter.",
        [
            "Déconnecté : l'invité n'a aucune carte réseau.",
            "Desconectado: el invitado no tiene tarjeta de red.",
            "Malkonektita: la gasto ne havas retkarton.",
        ],
    ),
    (
        "NAT: the guest reaches the internet, the LAN and this computer. This computer reaches the guest through port forwarding.",
        [
            "NAT : l'invité atteint internet, le réseau local et cet ordinateur. Cet ordinateur atteint l'invité par la redirection de ports.",
            "NAT: el invitado llega a internet, a la red local y a este equipo. Este equipo llega al invitado mediante el reenvío de puertos.",
            "NAT: la gasto atingas interreton, la lokan reton kaj ĉi tiun komputilon. Ĉi tiu komputilo atingas la gaston per porda plusendado.",
        ],
    ),
    (
        "Host-only: no internet or LAN. This computer reaches the guest through port forwarding, and the guest cannot open connections to this computer.",
        [
            "Hôte seul : ni internet ni réseau local. Cet ordinateur atteint l'invité par la redirection de ports, et l'invité ne peut pas ouvrir de connexion vers cet ordinateur.",
            "Solo anfitrión: sin internet ni red local. Este equipo llega al invitado mediante el reenvío de puertos, y el invitado no puede abrir conexiones hacia este equipo.",
            "Nur gastiganto: sen interreto kaj loka reto. Ĉi tiu komputilo atingas la gaston per porda plusendado, kaj la gasto ne povas malfermi konektojn al ĉi tiu komputilo.",
        ],
    ),
    (
        "Internal: a private segment shared with the other running Internal guests of this library, with no route to this computer, the LAN or the internet. There is no DHCP, so set addresses in the guests.",
        [
            "Interne : un segment privé partagé avec les autres invités internes en marche de cette bibliothèque, sans route vers cet ordinateur, le réseau local ou internet. Il n'y a pas de DHCP : réglez les adresses dans les invités.",
            "Interna: un segmento privado compartido con los otros invitados internos en marcha de esta biblioteca, sin ruta a este equipo, a la red local ni a internet. No hay DHCP: configure las direcciones en los invitados.",
            "Interna: privata segmento komuna kun la aliaj funkciantaj internaj gastoj de ĉi tiu biblioteko, sen vojo al ĉi tiu komputilo, la loka reto aŭ interreto. Ne estas DHCP: agordu adresojn en la gastoj.",
        ],
    ),
    (
        "Bridged: the guest joins the LAN as a computer of its own and gets its address from the LAN's DHCP server. Port forwarding does not apply.",
        [
            "Pont : l'invité rejoint le réseau local comme un ordinateur à part et reçoit son adresse du serveur DHCP du réseau. La redirection de ports ne s'applique pas.",
            "Puente: el invitado se une a la red local como un equipo más y recibe su dirección del servidor DHCP de la red. El reenvío de puertos no se aplica.",
            "Pontita: la gasto aliĝas al la loka reto kiel aparta komputilo kaj ricevas sian adreson de la DHCP-servilo de la reto. Porda plusendado ne validas.",
        ],
    ),
    (
        "Named network: attaches the guest to a library-defined virtual network with its own subnet, DHCP range, optional IPv6 and DNS domain, or isolated segment.",
        [
            "Réseau nommé : rattache l'invité à un réseau virtuel de la bibliothèque, avec son propre sous-réseau, sa plage DHCP, IPv6 et un domaine DNS facultatifs, ou un segment isolé.",
            "Red con nombre: conecta el invitado a una red virtual de la biblioteca, con su propia subred, rango DHCP, IPv6 y dominio DNS opcionales, o un segmento aislado.",
            "Nomita reto: ligas la gaston al virtuala reto de la biblioteko, kun propra subreto, DHCP-intervalo, laŭvola IPv6 kaj DNS-domajno, aŭ izolita segmento.",
        ],
    ),
];
