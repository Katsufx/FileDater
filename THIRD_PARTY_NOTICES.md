# Composants tiers — FileDater

FileDater 0.2.1 est distribué sous licence MIT (voir `LICENSE`).
Il dépend des composants suivants, utilisés conformément à leurs licences.

## Dépendances directes (Rust)

| Crate | Version | Licence | Usage |
|---|---|---|---|
| eframe | 0.29.1 | MIT OR Apache-2.0 | fenêtre et boucle d’application |
| egui | 0.29.1 | MIT OR Apache-2.0 | interface immédiate |
| image | 0.25.10 | MIT OR Apache-2.0 | décodage PNG, JPEG, GIF, BMP, WebP, TIFF, ICO et icône embarquée |
| rfd | 0.14.1 | MIT | boîtes de dialogue de fichiers (Windows et Linux) |
| serde | 1.0.229 | MIT OR Apache-2.0 | sérialisation de la configuration |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | format `config.json` |
| dirs | 5.0.1 | MIT OR Apache-2.0 | dossier `%APPDATA%` |
| walkdir | 2.5.0 | Unlicense OR MIT | scan récursif des dossiers |
| trash | 5.4.0 | MIT | envoi récupérable à la corbeille système (Windows ou Linux) |
| lofty | 0.22.4 | MIT OR Apache-2.0 | durée des fichiers audio et vidéo |
| chrono | 0.4.45 | MIT OR Apache-2.0 | horodatage des rapports |
| rodio | 0.22.2 | MIT OR Apache-2.0 | lecture audio (Symphonia, cpal) |
| ureq | 3.5.2 | MIT OR Apache-2.0 | téléchargement HTTPS de FFmpeg (Windows) |
| zip | 9.8.2 | MIT | extraction de l'archive FFmpeg et aperçu des fichiers Office |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | vérification SHA-256 de l’archive |
| windows | 0.58.0 | MIT OR Apache-2.0 | miniatures et API Win32 (Windows uniquement) |

## Dépendances transitives notables

| Crate | Version | Licence | Remarque |
|---|---|---|---|
| symphonia (+ modules) | 0.5.5 | MPL-2.0 | décodage audio MP3, FLAC, Vorbis, AAC ; code source publié sur crates.io |
| cpal | 0.17.3 | Apache-2.0 | sortie audio (WASAPI sous Windows, ALSA sous Linux) |
| winit | 0.30.13 | Apache-2.0 | fenêtrage |
| glutin / glow | 0.32.3 / 0.14.2 | Apache-2.0 / MIT OR Apache-2.0 OR Zlib | contexte OpenGL |
| ab_glyph | 0.2.32 | Apache-2.0 | rendu des polices |
| tiny-skia | 0.11.4 | BSD-3-Clause | rastérisation |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | TLS de ureq |
| ring | 0.17.14 | Apache-2.0 AND ISC | cryptographie de rustls |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | racines de confiance TLS |
| flate2 / zlib-rs | 1.1.11 / 0.6.8 | MIT OR Apache-2.0 / Zlib | décompression ZIP |
| epaint_default_fonts | 0.29.1 | (MIT OR Apache-2.0) AND OFL-1.1 AND LicenseRef-UFL-1.0 | polices Ubuntu et emoji embarquées par egui |

La liste exhaustive des paquets verrouillés se trouve dans `Cargo.lock`. Pour la
régénérer avec les licences :

```powershell
cargo metadata --format-version 1 |
  ConvertFrom-Json |
  ForEach-Object { $_.packages } |
  Select-Object name, version, license |
  Sort-Object name
```

Les textes complets des licences MIT et Apache-2.0 sont fournis par les crates
dans le registre Cargo (`~/.cargo/registry/src/.../LICENSE-*`).

## FFmpeg (composant externe facultatif)

La lecture vidéo intégrée appelle **FFmpeg** en sous-processus. FFmpeg n’est
**pas** livré avec FileDater et n’est pas lié statiquement.

- Au premier lancement, si aucun FFmpeg n’est détecté, FileDater propose de
  télécharger le build **LGPL partagé** `ffmpeg-master-latest-win64-lgpl-shared.zip`
  depuis [FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases).
- L'archive est vérifiée avec le fichier `checksums.sha256` du même release avant
  extraction dans `%LOCALAPPDATA%\FileDater\ffmpeg`.
- Sous Linux, FileDater ne télécharge rien : il utilise le paquet `ffmpeg` de la
  distribution, la variable `FILEDATER_FFMPEG`, ou le binaire trouvé dans le `PATH`.
- Les builds **GPL** ou **nonfree** ne doivent pas être redistribués avec
  FileDater sans en respecter les obligations supplémentaires.
- FFmpeg est un projet indépendant : <https://ffmpeg.org/legal.html>.
- Un utilisateur peut aussi fournir son propre binaire via `FILEDATER_FFMPEG`,
  à côté de l’exécutable (`ffmpeg.exe`, `ffmpeg/bin/ffmpeg.exe`), ou dans le
  `PATH`. Un FFmpeg déjà présent n’est jamais remplacé.
- Si vous redistribuez FileDater avec un binaire FFmpeg LGPL, joignez la
  licence LGPL 2.1, le texte de copyright de FFmpeg et l’offre de code source
  correspondant au binaire fourni (par exemple un lien vers
  <https://ffmpeg.org/download.html> et la version exacte utilisée). Le fichier
  `LICENSE.txt` extrait de l’archive est conservé à côté du binaire installé.

Sans FFmpeg, FileDater reste pleinement fonctionnel : seule la lecture vidéo
est remplacée par une miniature système sous Windows et un message explicatif.

## Contenus créés par l’utilisateur

FileDater n’embarque aucun média, aucune police supplémentaire et aucun codec
propriétaire. Les aperçus et miniatures sont générés localement à partir des
fichiers choisis par l’utilisateur.
