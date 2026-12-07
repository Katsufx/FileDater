# Installer FileDater / Install FileDater / Instalar FileDater

**Français** · [English](#english) · [Español](#español)

---

## Français

Ce dossier contient tout le nécessaire pour installer FileDater 0.2.1 sous Windows 10
ou 11 (64 bits), sans droits administrateur. FileDater est développé par **Katsu**.

### Contenu

- `FileDater-0.2.1-setup.exe` : installateur Windows (Inno Setup), généré dans
  `dist\installer\` du projet ; c’est le seul fichier à copier sur l’autre PC.
- `README.md` : présentation et fonctionnalités.
- `INSTALL.md` : ce guide.
- `LICENSE` : licence MIT de FileDater.
- `THIRD_PARTY_NOTICES.md` : licences des composants tiers.
- `ffmpeg\LIRE-MOI.txt` : note sur FFmpeg (facultatif, téléchargé à la demande).

### Installation

1. Copiez `FileDater-0.2.1-setup.exe` sur l’autre ordinateur.
2. Double-cliquez sur le fichier.
3. Si Windows SmartScreen affiche un avertissement (éditeur non signé), cliquez sur
   **Informations complémentaires**, puis **Exécuter quand même**.
4. Suivez l’assistant. L’installation se fait dans
   `%LOCALAPPDATA%\Programs\FileDater` ; aucun droit administrateur n’est demandé.
5. Un raccourci **FileDater** est créé dans le menu Démarrer. Un raccourci Bureau est
   proposé (case à cocher).

L’assistant s’affiche en français, en anglais ou en espagnol selon la langue de Windows.

### Premier lancement, langue et FFmpeg

Au premier lancement, l’interface adopte la langue de Windows (`fr`, `en` ou `es`), avec
repli sur le français. Un sélecteur **FR | EN | ES** permet de changer de langue à tout
moment ; le choix est mémorisé dans `%APPDATA%\FileDater\config.json`.

FileDater fonctionne sans FFmpeg : images, texte et audio sont disponibles immédiatement.
La lecture **vidéo** nécessite FFmpeg.

Si FFmpeg est absent, une fenêtre **« Activer la lecture vidéo »** propose de l’installer :

- **Installer pour moi** télécharge un build LGPL depuis FFmpeg-Builds, vérifie son
  SHA-256 et l’extrait dans `%LOCALAPPDATA%\FileDater\ffmpeg\bin` (environ 83 Mo) ;
- aucun droit administrateur, aucune modification du `PATH` ni du registre ;
- **Plus tard** ferme la fenêtre ; un lien **« Installer FFmpeg… »** reste disponible sur
  l’accueil ;
- **Ne plus proposer au démarrage** mémorise le choix.

Hors ligne, l’installation automatique échouera : choisissez **Plus tard**, puis installez
FFmpeg manuellement (voir ci-dessous).

### FFmpeg manuel

Placez un build LGPL partagé à l’un des emplacements suivants :

- `%LOCALAPPDATA%\FileDater\ffmpeg\bin\ffmpeg.exe` ;
- à côté de `filedater.exe` : `ffmpeg.exe`, `ffmpeg\ffmpeg.exe` ou
  `ffmpeg\bin\ffmpeg.exe` ;
- ou définissez la variable `FILEDATER_FFMPEG` vers le chemin complet de `ffmpeg.exe`.

Le build « shared » exige toutes les DLL du dossier `bin`, pas seulement `ffmpeg.exe`.
Un FFmpeg déjà présent n’est jamais remplacé.

### Données et journal

Tout reste local, dans le profil de l’utilisateur :

- `%APPDATA%\FileDater\config.json` : favoris, volume, langue, choix FFmpeg ;
- `%APPDATA%\FileDater\reports\activity.log` : erreurs non fatales ;
- `%APPDATA%\FileDater\reports\crash-*.txt` : rapports de plantage.

Aucun fichier de l’utilisateur n’est envoyé sur le réseau. Le seul accès réseau est le
téléchargement de FFmpeg, déclenché par l’utilisateur.

### Désinstallation

- **Paramètres > Applications > Applications installées > FileDater > Désinstaller**, ou
- **Menu Démarrer > FileDater > Désinstaller FileDater**, ou
- `%LOCALAPPDATA%\Programs\FileDater\unins000.exe`.

La désinstallation retire le programme et ses raccourcis. Les données de
`%APPDATA%\FileDater` et le FFmpeg de `%LOCALAPPDATA%\FileDater\ffmpeg` sont conservés ;
supprimez-les manuellement pour un nettoyage complet.

### Dépannage

- **SmartScreen / antivirus** : l’installateur et l’application ne sont pas signés.
  Vérifiez l’origine du fichier, puis autorisez-le.
- **La vidéo ne s’affiche pas** : FFmpeg est absent ou incomplet. Utilisez
  « Installer FFmpeg… » ou la section manuelle ci-dessus.
- **Pas d’audio** : vérifiez la sortie audio Windows et le volume dans l’application.
- **Rapport** : bouton **Rapport** dans l’application pour copier le journal local.

### Configuration requise

- Windows 10 ou 11, 64 bits.
- Pilote graphique avec OpenGL 3.3 (ou ANGLE/Direct3D selon la configuration).
- Environ 30 Mo pour l’application ; 83 Mo supplémentaires si FFmpeg est installé.

### Linux (depuis les sources)

Il n’y a pas encore d’installateur `.deb` ou AppImage, mais une archive prête à
l’emploi est fournie : `FileDater-0.2.1-linux-x86_64.tar.gz`. Elle contient le binaire
`filedater`, les sources et les scripts ci-dessous.

Installez les dépendances (elles servent aussi à recompiler) :

```bash
sudo apt install build-essential pkg-config libasound2-dev libxkbcommon-dev \
  libxkbcommon-x11-0 libx11-dev libxi-dev libwayland-dev libgl1-mesa-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  xdg-utils ffmpeg
```

Utilisez l’archive fournie :

```bash
tar -xzf FileDater-0.2.1-linux-x86_64.tar.gz
cd FileDater-0.2.1-linux
./filedater
```

Pour recompiler depuis les sources :

```bash
cargo build --release
./target/release/filedater
```

Sous X11, `libxkbcommon-x11-0` est requis au démarrage (Wayland utilise seulement
`libxkbcommon0`). Les scripts `tools/linux-deps.sh`, `tools/linux-build.sh`,
`tools/linux-smoke.sh` et `tools/linux-package.sh` automatisent l’installation, la
compilation, le test de démarrage et l’assemblage de l’archive. Le fichier
`SHA256SUMS.txt` de l’archive vérifie son contenu ; le hash du
`.tar.gz` est publié à côté de l’archive.

FFmpeg n’est pas embarqué : installez le paquet `ffmpeg` (ou pointez
`FILEDATER_FFMPEG` vers un binaire). La configuration et les rapports sont dans
`~/.config/FileDater` ; les fichiers supprimés vont dans la corbeille du bureau.

---

## English

This folder contains everything needed to install FileDater 0.2.1 on Windows 10 or 11
(64-bit), without administrator rights. FileDater is developed by **Katsu**.

### Contents

- `FileDater-0.2.1-setup.exe`: Windows installer (Inno Setup), generated in the
  project’s `dist\installer\` folder; the only file to copy to the other PC.
- `README.md`: overview and features.
- `INSTALL.md`: this guide.
- `LICENSE`: FileDater’s MIT licence.
- `THIRD_PARTY_NOTICES.md`: third-party licences.
- `ffmpeg\LIRE-MOI.txt`: note about FFmpeg (optional, downloaded on demand).

### Installation

1. Copy `FileDater-0.2.1-setup.exe` to the other computer.
2. Double-click the file.
3. If Windows SmartScreen shows a warning (unsigned publisher), click **More info**,
   then **Run anyway**.
4. Follow the wizard. Installation goes to `%LOCALAPPDATA%\Programs\FileDater`; no
   administrator rights are requested.
5. A **FileDater** shortcut is created in the Start menu. A desktop shortcut is offered
   (checkbox).

The wizard is shown in French, English or Spanish according to the Windows language.

### First launch, language and FFmpeg

On first launch the interface follows the Windows language (`fr`, `en` or `es`), falling
back to French. A **FR | EN | ES** selector lets you change language at any time; the
choice is stored in `%APPDATA%\FileDater\config.json`.

FileDater works without FFmpeg: images, text and audio are available immediately.
**Video** playback requires FFmpeg.

If FFmpeg is missing, an **“Enable video playback”** window offers to install it:

- **Install for me** downloads an LGPL build from FFmpeg-Builds, verifies its SHA-256
  and extracts it to `%LOCALAPPDATA%\FileDater\ffmpeg\bin` (about 83 MB);
- no administrator rights, no changes to `PATH` or the registry;
- **Later** closes the window; an **“Install FFmpeg…”** link stays available on the home
  screen;
- **Do not offer this at startup again** saves the choice.

Offline, the automatic install will fail: choose **Later**, then install FFmpeg manually
(see below).

### Manual FFmpeg

Place a shared LGPL build in one of these locations:

- `%LOCALAPPDATA%\FileDater\ffmpeg\bin\ffmpeg.exe`;
- next to `filedater.exe`: `ffmpeg.exe`, `ffmpeg\ffmpeg.exe` or `ffmpeg\bin\ffmpeg.exe`;
- or set the `FILEDATER_FFMPEG` variable to the full path of `ffmpeg.exe`.

The “shared” build requires every DLL in the `bin` folder, not just `ffmpeg.exe`. An
existing FFmpeg is never replaced.

### Data and log

Everything stays local, in the user profile:

- `%APPDATA%\FileDater\config.json`: favourites, volume, language, FFmpeg choice;
- `%APPDATA%\FileDater\reports\activity.log`: non-fatal errors;
- `%APPDATA%\FileDater\reports\crash-*.txt`: crash reports.

No user file is sent over the network. The only network access is the FFmpeg download,
triggered by the user.

### Uninstallation

- **Settings > Apps > Installed apps > FileDater > Uninstall**, or
- **Start menu > FileDater > Uninstall FileDater**, or
- `%LOCALAPPDATA%\Programs\FileDater\unins000.exe`.

Uninstallation removes the program and its shortcuts. Data in `%APPDATA%\FileDater` and
FFmpeg in `%LOCALAPPDATA%\FileDater\ffmpeg` are kept; delete them manually for a full
cleanup.

### Troubleshooting

- **SmartScreen / antivirus**: the installer and app are unsigned. Check the file’s
  origin, then allow it.
- **Video does not show**: FFmpeg is missing or incomplete. Use “Install FFmpeg…” or the
  manual section above.
- **No audio**: check the Windows audio output and the volume in the app.
- **Report**: the **Report** button in the app copies the local log.

### Requirements

- Windows 10 or 11, 64-bit.
- Graphics driver with OpenGL 3.3 (or ANGLE/Direct3D depending on the configuration).
- About 30 MB for the app; 83 MB more if FFmpeg is installed.

### Linux (from source)

There is no `.deb` or AppImage installer yet, but a ready-to-use archive is provided:
`FileDater-0.2.1-linux-x86_64.tar.gz`. It contains the `filedater` binary, the sources
and the scripts below.

Install the dependencies (also needed to rebuild):

```bash
sudo apt install build-essential pkg-config libasound2-dev libxkbcommon-dev \
  libxkbcommon-x11-0 libx11-dev libxi-dev libwayland-dev libgl1-mesa-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  xdg-utils ffmpeg
```

Use the provided archive:

```bash
tar -xzf FileDater-0.2.1-linux-x86_64.tar.gz
cd FileDater-0.2.1-linux
./filedater
```

To rebuild from source:

```bash
cargo build --release
./target/release/filedater
```

Under X11, `libxkbcommon-x11-0` is required at startup (Wayland only needs
`libxkbcommon0`). The `tools/linux-deps.sh`, `tools/linux-build.sh`,
`tools/linux-smoke.sh` and `tools/linux-package.sh` scripts automate install, build,
startup testing and archive packaging. The archive’s `SHA256SUMS.txt` verifies its
contents; the `.tar.gz` hash is published next
to it.

FFmpeg is not bundled: install the `ffmpeg` package (or point `FILEDATER_FFMPEG` to a
binary). Configuration and reports live in `~/.config/FileDater`; deleted files go to
the desktop trash.

---

## Español

Esta carpeta contiene todo lo necesario para instalar FileDater 0.2.1 en Windows 10 u 11
(64 bits), sin permisos de administrador. FileDater está desarrollado por **Katsu**.

### Contenido

- `FileDater-0.2.1-setup.exe`: instalador de Windows (Inno Setup), generado en
  `dist\installer\` del proyecto; el único archivo que hay que copiar al otro PC.
- `README.md`: presentación y funciones.
- `INSTALL.md`: esta guía.
- `LICENSE`: licencia MIT de FileDater.
- `THIRD_PARTY_NOTICES.md`: licencias de componentes de terceros.
- `ffmpeg\LIRE-MOI.txt`: nota sobre FFmpeg (opcional, se descarga a petición).

### Instalación

1. Copia `FileDater-0.2.1-setup.exe` al otro ordenador.
2. Haz doble clic en el archivo.
3. Si Windows SmartScreen muestra un aviso (editor no firmado), haz clic en **Más
   información** y luego en **Ejecutar de todos modos**.
4. Sigue el asistente. La instalación se realiza en
   `%LOCALAPPDATA%\Programs\FileDater`; no se piden permisos de administrador.
5. Se crea un acceso directo **FileDater** en el menú Inicio. Se ofrece un acceso directo
   en el escritorio (casilla).

El asistente se muestra en francés, inglés o español según el idioma de Windows.

### Primer inicio, idioma y FFmpeg

En el primer inicio, la interfaz adopta el idioma de Windows (`fr`, `en` o `es`), con
repliegue al francés. Un selector **FR | EN | ES** permite cambiar de idioma en cualquier
momento; la elección se guarda en `%APPDATA%\FileDater\config.json`.

FileDater funciona sin FFmpeg: las imágenes, el texto y el audio están disponibles de
inmediato. La reproducción de **vídeo** requiere FFmpeg.

Si FFmpeg no está instalado, una ventana **«Activar la reproducción de vídeo»** propone
instalarlo:

- **Instalar por mí** descarga una compilación LGPL de FFmpeg-Builds, verifica su SHA-256
  y la extrae en `%LOCALAPPDATA%\FileDater\ffmpeg\bin` (unos 83 MB);
- sin permisos de administrador, sin cambios en `PATH` ni en el registro;
- **Más tarde** cierra la ventana; un enlace **«Instalar FFmpeg…»** sigue disponible en
  el inicio;
- **No volver a ofrecerlo al iniciar** guarda la elección.

Sin conexión, la instalación automática fallará: elige **Más tarde** e instala FFmpeg
manualmente (ver abajo).

### FFmpeg manual

Coloca una compilación LGPL compartida en una de estas ubicaciones:

- `%LOCALAPPDATA%\FileDater\ffmpeg\bin\ffmpeg.exe`;
- junto a `filedater.exe`: `ffmpeg.exe`, `ffmpeg\ffmpeg.exe` o
  `ffmpeg\bin\ffmpeg.exe`;
- o define la variable `FILEDATER_FFMPEG` con la ruta completa de `ffmpeg.exe`.

La compilación «shared» requiere todas las DLL de la carpeta `bin`, no solo
`ffmpeg.exe`. Un FFmpeg ya presente nunca se reemplaza.

### Datos y registro

Todo permanece local, en el perfil del usuario:

- `%APPDATA%\FileDater\config.json`: favoritos, volumen, idioma, elección de FFmpeg;
- `%APPDATA%\FileDater\reports\activity.log`: errores no fatales;
- `%APPDATA%\FileDater\reports\crash-*.txt`: informes de fallos.

Ningún archivo del usuario se envía por la red. El único acceso a la red es la descarga
de FFmpeg, iniciada por el usuario.

### Desinstalación

- **Configuración > Aplicaciones > Aplicaciones instaladas > FileDater > Desinstalar**,
  o
- **Menú Inicio > FileDater > Desinstalar FileDater**, o
- `%LOCALAPPDATA%\Programs\FileDater\unins000.exe`.

La desinstalación elimina el programa y sus accesos directos. Los datos de
`%APPDATA%\FileDater` y el FFmpeg de `%LOCALAPPDATA%\FileDater\ffmpeg` se conservan;
bórralos manualmente para una limpieza completa.

### Solución de problemas

- **SmartScreen / antivirus**: el instalador y la aplicación no están firmados. Verifica
  el origen del archivo y autorízalo.
- **El vídeo no se muestra**: FFmpeg no está instalado o está incompleto. Usa
  «Instalar FFmpeg…» o la sección manual anterior.
- **Sin audio**: comprueba la salida de audio de Windows y el volumen de la aplicación.
- **Informe**: el botón **Informe** de la aplicación copia el registro local.

### Requisitos

- Windows 10 u 11, 64 bits.
- Controlador gráfico con OpenGL 3.3 (o ANGLE/Direct3D según la configuración).
- Unos 30 MB para la aplicación; 83 MB más si se instala FFmpeg.

### Linux (desde el código fuente)

Todavía no hay instalador `.deb` ni AppImage, pero se incluye un archivo listo para
usar: `FileDater-0.2.1-linux-x86_64.tar.gz`. Contiene el binario `filedater`, las
fuentes y los scripts siguientes.

Instala las dependencias (también hacen falta para recompilar):

```bash
sudo apt install build-essential pkg-config libasound2-dev libxkbcommon-dev \
  libxkbcommon-x11-0 libx11-dev libxi-dev libwayland-dev libgl1-mesa-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  xdg-utils ffmpeg
```

Usa el archivo incluido:

```bash
tar -xzf FileDater-0.2.1-linux-x86_64.tar.gz
cd FileDater-0.2.1-linux
./filedater
```

Para recompilar desde las fuentes:

```bash
cargo build --release
./target/release/filedater
```

En X11, `libxkbcommon-x11-0` es obligatorio al arrancar (Wayland solo necesita
`libxkbcommon0`). Los scripts `tools/linux-deps.sh`, `tools/linux-build.sh`,
`tools/linux-smoke.sh` y `tools/linux-package.sh` automatizan la instalación, la
compilación, la prueba de arranque y el montaje del archivo. El `SHA256SUMS.txt` del
archivo verifica su contenido; el hash del `.tar.gz`
se publica junto a él.

FFmpeg no está incluido: instala el paquete `ffmpeg` (o apunta `FILEDATER_FFMPEG` a un
binario). La configuración y los informes están en `~/.config/FileDater`; los archivos
eliminados van a la papelera del escritorio.
