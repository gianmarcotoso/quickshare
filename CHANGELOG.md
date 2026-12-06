# Changelog

Cambiamenti visibili a chi usa quickshare, dal più recente. Le versioni seguono il [versionamento semantico](https://semver.org/lang/it/).

## [Non rilasciato]

## [0.1.2] — 2026-12-06

### Aggiunto

- Appena il telefono si collega all'hotspot si apre da solo una pagina con il link per inviare i file e un pulsante per copiarlo, da aprire poi in Safari o Chrome: non serve più inquadrare il QR code.
- Si può scegliere nella configurazione il fuso orario dell'ora locale scritta accanto a quella UTC; senza scelta si usa quello del computer. Ogni registro dichiara nell'intestazione il fuso che usa, e tutte le sue righe lo rispettano.

### Corretto

- Riprovare un file di cui non era stato possibile calcolare l'impronta ora la ricalcola, invece di restare per sempre in calcolo.
- Un file inviato di nuovo mentre la sua impronta è ancora in calcolo mostra lo stesso avanzamento dell'originale.
- La pagina avvisa quando un invio non è stato chiuso correttamente e spiega che il suo registro verrà sigillato alla chiusura di quickshare.
- Una porta inesistente o una dimensione massima negativa nella configurazione ora fermano quickshare con un messaggio chiaro, invece di ascoltare in silenzio su un'altra porta o di ignorare il limite.

### Modificato

- Lo script di avvio funziona solo con l'hotspot di quickshare attivo e non ripiega più sulla rete a cui il computer è collegato.
- La lingua scelta nella pagina viene ricordata in un modo diverso: una scelta fatta con una versione precedente viene dimenticata una volta e la pagina riparte nella lingua del browser.

## [0.1.1] — 2026-10-22

### Aggiunto

- quickshare è distribuito con licenza GPL-3.0.

### Modificato

- Ritocchi grafici nell'intestazione della pagina: spaziatura del nome e dimensione dell'icona del tema.

## [0.1.0] — 2026-10-13

Prima versione.

- Pagina web inclusa nel programma, da cui un dispositivo collegato alla stessa rete invia uno o più file.
- Accesso con un codice di sessione generato a ogni avvio, contenuto nel link e nel QR code mostrati nel terminale.
- Impronta SHA-256 di ogni file calcolata sia nel browser sia sul computer e confrontata a ogni invio.
- Una cartella per ogni invio, con un registro in UTC sigillato dallo SHA-256 delle righe precedenti.
- Nomi uguali numerati invece di sovrascritti; invii interrotti cancellati e annotati nel registro.
- Versione, commit e impronta del programma nel terminale e in ogni registro.
- Uno script che crea un hotspot Wi-Fi WPA3 e uno che apre la porta sul firewall solo per la durata della sessione.
- Download per Linux x86_64, Windows x86_64 e macOS arm64.

[Non rilasciato]: https://github.com/gianmarcotoso/quickshare/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/gianmarcotoso/quickshare/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/gianmarcotoso/quickshare/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/gianmarcotoso/quickshare/releases/tag/v0.1.0
