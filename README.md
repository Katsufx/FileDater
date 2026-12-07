# FileDater

**Français** · [English](#english) · [Español](#español)

---

## Français

FileDater range vos fichiers comme une application de dating : un fichier à la fois, vous choisissez **Garder**, un dossier destination, ou la **Corbeille**. Aucune règle à écrire, aucun compte, aucun cloud.

Je l'ai écrit pour un besoin simple : vider un dossier en vrac (téléchargements, photos, factures) sans script ni tri manuel interminable. Tout reste sur la machine.

### Installation

Prérequis : [Rust](https://rustup.rs/) et, sous Windows, les Build Tools Visual Studio (C++) ou la chaîne GNU utilisée par `run.ps1`.

Windows 10/11 (64 bits), sans droits administrateur :

```powershell
cargo build --release
Copy-Item "target\release\filedater.exe" dist\filedater.exe
.\installer\build-installer.ps1
# → dist\installer\FileDater-0.2.1-setup.exe
```

Pour lancer depuis les sources : `.\run.ps1`.

Linux (Debian/Ubuntu) :

```bash
sudo bash tools/linux-deps.sh
bash tools/linux-build.sh
# binaire : ${CARGO_TARGET_DIR:-$HOME/.cache/filedater-target}/release/filedater
```

Archive prête à l'emploi : `dist/release/FileDater-0.2.1-linux-x86_64.tar.gz` (binaire, sources, docs, scripts).

### Utilisation

Entrée : un dossier en vrac. Sortie : chaque fichier est déplacé dans le dossier choisi, conservé sur place, ou envoyé à la corbeille.

```text
~/Téléchargements/
  facture-2026-01.pdf
  photo-plage.jpg
  notes.txt

→ ~/Documents/Factures/facture-2026-01.pdf
→ ~/Documents/Photos/photo-plage.jpg
→ notes.txt (gardé sur place)
```

Ajoutez un dossier source et vos dossiers destinations, puis cliquez sur **Garder**, un dossier, ou **Corbeille**. `Ctrl+Z` annule le dernier déplacement (pas la corbeille). Les collisions deviennent `nom (1).ext`, `nom (2).ext`.

### Tests

```bash
cargo test
```

Sous Windows, avec la chaîne GNU du projet :

```powershell
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
cargo test
```

### Configuration

`config.json` dans `%APPDATA%\FileDater` (Windows) ou `~/.config/FileDater` (Linux) :

| Clé | Rôle | Défaut |
|---|---|---|
| `favorites` | dossiers destinations | `[]` |
| `volume` | volume audio, 0.0–1.0 | `0.8` |
| `language` | `"fr"`, `"en"`, `"es"` ou `null` (auto) | `null` |
| `ffmpeg_prompt_dismissed` | ne plus proposer FFmpeg | `false` |
| `last_seen_crash` | dernier rapport acquitté | `null` |

Variable `FILEDATER_FFMPEG` : chemin complet de `ffmpeg`. Référence détaillée : `INSTALL.md`.

### Licence

MIT — voir `LICENSE`. Composants tiers : `THIRD_PARTY_NOTICES.md`. FFmpeg n'est pas distribué : il est téléchargé à la demande (Windows) ou fourni par le système (Linux).

### Détails

- 100 % local : aucun compte, aucun envoi de fichiers. Seul le téléchargement facultatif de FFmpeg utilise le réseau.
- Scan plafonné à 50 000 fichiers ; au-delà, choisissez un dossier plus précis.
- L'historique d'annulation vit en mémoire et disparaît à la fermeture.
- La corbeille est récupérable depuis le système ; `Ctrl+Z` ne la restaure pas.
- FFmpeg est requis pour la vidéo, pas pour le reste.

**Triez vos fichiers comme sur une application de dating.**

---

## English

FileDater sorts your files like a dating app: one file at a time, you pick **Keep**, a destination folder, or the **Trash**. No rules to write, no account, no cloud.

I wrote it for one simple need: clearing a messy folder (downloads, photos, invoices) without a script or endless manual sorting. Everything stays on your machine.

### Installation

Prerequisites: [Rust](https://rustup.rs/) and, on Windows, the Visual Studio Build Tools (C++) or the GNU toolchain used by `run.ps1`.

Windows 10/11 (64-bit), no administrator rights:

```powershell
cargo build --release
Copy-Item "target\release\filedater.exe" dist\filedater.exe
.\installer\build-installer.ps1
# → dist\installer\FileDater-0.2.1-setup.exe
```

Run from source with `.\run.ps1`.

Linux (Debian/Ubuntu):

```bash
sudo bash tools/linux-deps.sh
bash tools/linux-build.sh
# binary: ${CARGO_TARGET_DIR:-$HOME/.cache/filedater-target}/release/filedater
```

Ready-made archive: `dist/release/FileDater-0.2.1-linux-x86_64.tar.gz` (binary, sources, docs, scripts).

### Usage

Input: one messy folder. Output: each file moved to the chosen folder, kept in place, or sent to the trash.

```text
~/Downloads/
  invoice-2026-01.pdf
  beach-photo.jpg
  notes.txt

→ ~/Documents/Invoices/invoice-2026-01.pdf
→ ~/Documents/Photos/beach-photo.jpg
→ notes.txt (kept in place)
```

Add a source folder and your destination folders, then click **Keep**, a folder, or **Trash**. `Ctrl+Z` undoes the last move (not the trash). Collisions become `name (1).ext`, `name (2).ext`.

### Tests

```bash
cargo test
```

On Windows, with the project's GNU toolchain:

```powershell
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
cargo test
```

### Configuration

`config.json` in `%APPDATA%\FileDater` (Windows) or `~/.config/FileDater` (Linux):

| Key | Purpose | Default |
|---|---|---|
| `favorites` | destination folders | `[]` |
| `volume` | audio volume, 0.0–1.0 | `0.8` |
| `language` | `"fr"`, `"en"`, `"es"`, or `null` (auto) | `null` |
| `ffmpeg_prompt_dismissed` | stop offering FFmpeg | `false` |
| `last_seen_crash` | last acknowledged crash report | `null` |

`FILEDATER_FFMPEG` environment variable: full path to `ffmpeg`. Full reference: `INSTALL.md`.

### License

MIT — see `LICENSE`. Third-party components: `THIRD_PARTY_NOTICES.md`. FFmpeg is not bundled: it is downloaded on demand (Windows) or provided by the system (Linux).

### Details

- 100% local: no account, no file uploads. Only the optional FFmpeg download uses the network.
- Scan capped at 50,000 files; above that, pick a narrower folder.
- Undo history lives in memory and is lost when the app closes.
- The trash is recoverable from the system; `Ctrl+Z` does not restore it.
- FFmpeg is required for video, not for anything else.

**Sort your files like a dating app.**

---

## Español

FileDater ordena tus archivos como una aplicación de citas: un archivo a la vez, eliges **Guardar**, una carpeta destino o la **Papelera**. Sin reglas que escribir, sin cuenta, sin nube.

Lo escribí para una necesidad simple: vaciar una carpeta desordenada (descargas, fotos, facturas) sin scripts ni una clasificación manual interminable. Todo se queda en tu máquina.

### Instalación

Requisitos: [Rust](https://rustup.rs/) y, en Windows, las Build Tools de Visual Studio (C++) o la cadena GNU que usa `run.ps1`.

Windows 10/11 (64 bits), sin permisos de administrador:

```powershell
cargo build --release
Copy-Item "target\release\filedater.exe" dist\filedater.exe
.\installer\build-installer.ps1
# → dist\installer\FileDater-0.2.1-setup.exe
```

Para ejecutar desde las fuentes: `.\run.ps1`.

Linux (Debian/Ubuntu):

```bash
sudo bash tools/linux-deps.sh
bash tools/linux-build.sh
# binario: ${CARGO_TARGET_DIR:-$HOME/.cache/filedater-target}/release/filedater
```

Archivo listo para usar: `dist/release/FileDater-0.2.1-linux-x86_64.tar.gz` (binario, fuentes, docs, scripts).

### Uso

Entrada: una carpeta desordenada. Salida: cada archivo se mueve a la carpeta elegida, se queda en su sitio o va a la papelera.

```text
~/Descargas/
  factura-2026-01.pdf
  foto-playa.jpg
  notas.txt

→ ~/Documentos/Facturas/factura-2026-01.pdf
→ ~/Documentos/Fotos/foto-playa.jpg
→ notas.txt (se queda en su sitio)
```

Añade una carpeta de origen y tus carpetas destino, y pulsa **Guardar**, una carpeta o **Papelera**. `Ctrl+Z` deshace el último movimiento (no la papelera). Las colisiones se renombran `nombre (1).ext`, `nombre (2).ext`.

### Pruebas

```bash
cargo test
```

En Windows, con la cadena GNU del proyecto:

```powershell
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
cargo test
```

### Configuración

`config.json` en `%APPDATA%\FileDater` (Windows) o `~/.config/FileDater` (Linux):

| Clave | Función | Defecto |
|---|---|---|
| `favorites` | carpetas destino | `[]` |
| `volume` | volumen de audio, 0.0–1.0 | `0.8` |
| `language` | `"fr"`, `"en"`, `"es"` o `null` (auto) | `null` |
| `ffmpeg_prompt_dismissed` | dejar de ofrecer FFmpeg | `false` |
| `last_seen_crash` | último informe de fallo aceptado | `null` |

Variable `FILEDATER_FFMPEG`: ruta completa de `ffmpeg`. Referencia detallada: `INSTALL.md`.

### Licencia

MIT — ver `LICENSE`. Componentes de terceros: `THIRD_PARTY_NOTICES.md`. FFmpeg no se distribuye: se descarga a petición (Windows) o lo proporciona el sistema (Linux).

### Detalles

- 100 % local: sin cuenta, sin subir archivos. Solo la descarga opcional de FFmpeg usa la red.
- Escaneo limitado a 50 000 archivos; por encima, elige una carpeta más concreta.
- El historial de deshacer vive en memoria y se pierde al cerrar.
- La papelera se recupera desde el sistema; `Ctrl+Z` no la restaura.
- FFmpeg es necesario para el vídeo, no para el resto.

**Ordena tus archivos como en una aplicación de citas.**
