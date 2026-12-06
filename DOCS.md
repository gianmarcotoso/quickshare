# quickshare — documentazione

Generata da Admiral: non modificare a mano.

## Indice

- [Panoramica](#panoramica)
- [Esercizio](#esercizio)
  - [Configurazione e CLI](#configurazione-e-cli)
  - [Rete](#rete)
  - [Lotti e registri](#lotti-e-registri)
  - [Build e rilascio](#build-e-rilascio)
- [Server](#server)
  - [Endpoint ed errori](#endpoint-ed-errori)
  - [Ricezione dei file](#ricezione-dei-file)
  - [Test](#test)
- [Pagina di invio](#pagina-di-invio)
  - [Flusso di invio](#flusso-di-invio)
  - [Sviluppo](#sviluppo)

## Panoramica

quickshare riceve file da un browser sulla stessa rete. Un portatile avvia un hotspot Wi-Fi ed esegue `quickshare`; il cliente si collega all'hotspot, inquadra il QR code mostrato nel terminale, sceglie i file nel browser e preme **Carica**. Ogni file arriva in una cartella dedicata, con lo SHA-256 calcolato sia sul telefono sia sul computer e un registro sigillato da riportare in un verbale.

Sul telefono non si installa nulla: va bene qualunque browser, iOS o Android.

### Come si compongono le parti

Un'installazione è un binario (con la pagina web inclusa), un `config.ini` facoltativo e una cartella dati.

- **Server** (`apps/api`, crate Rust `quickshare`): server HTTP con Axum e una piccola CLI. Serve la pagina, espone un'API protetta da token per creare i lotti e ricevere i file, e scrive file e registri su disco. Vedi [Server](#server).
- **Pagina** (`apps/web`, React + TypeScript + Vite): la pagina di invio. Il suo build (`apps/web/dist`) è incluso nel binario. Calcola l'hash di ogni file nel browser, invia i file uno alla volta e confronta il suo hash con quello restituito dal server. Vedi [Pagina di invio](#pagina-di-invio).
- **Script** (`scripts/`): `hotspot.sh` crea un hotspot WPA3 con NetworkManager, con il DNS che fa partire il captive portal; `serve.sh` avvia quickshare sull'hotspot e, per la durata della sessione, inoltra la porta 80 a quickshare e ne apre la porta (con firewalld, o con nftables se firewalld non c'è). quickshare gira sempre su questo hotspot. Il binario non modifica mai il sistema. Vedi [Rete](#rete).

Il workspace npm (`apps/*`) tiene insieme le due app:

| Comando | Effetto |
| --- | --- |
| `npm run dev:api` | `cargo run` in `apps/api` (usa `apps/api/config.ini`, se esiste) |
| `npm run dev:web` | dev server Vite su `:$APP_LOCAL_PORT` (default `5176`), con proxy di `/api` verso `$API_URL` (default `http://localhost:3030`) |
| `npm run build` | build di produzione da zero (`scripts/build.mjs`); `-- --target <triple>` per un'altra piattaforma, `-- --xwin` per cargo-xwin |
| `npm run api-gen` | rigenera il client orval in `apps/web/src/api` dallo spec del server avviato |
| `npm run lint` | eslint della pagina |
| `npm run format` | prettier |

### Una sessione tipica

1. `scripts/hotspot.sh start`: il cliente inquadra il QR del Wi-Fi e si collega.
2. `scripts/serve.sh`: quickshare ascolta sull'IP dell'hotspot con il captive portal, e stampa anche l'URL della pagina con il token di sessione e il suo QR code.
3. Il telefono del cliente apre da solo la finestra del captive portal con il link della sessione: il cliente lo copia e lo apre in Safari o Chrome (in alternativa inquadra il QR del terminale).
4. Il cliente sceglie i file e preme Carica: la pagina crea un lotto, invia i file e chiude il lotto, che sigilla il suo registro.
5. Ctrl+C ferma quickshare (i lotti aperti vengono sigillati), poi `scripts/hotspot.sh stop`.

### Verifiche prima di chiudere un lavoro

`cargo test` e `cargo clippy --all-targets` in `apps/api`; `npx tsc -b` e `npm run lint` in `apps/web`. Dopo ogni modifica a endpoint o DTO si aggiornano `#[utoipa::path]` e `openapi.rs`, poi `npm run api-gen`; il client generato in `apps/web/src/api` non si modifica mai a mano.

### Sezioni

- [Esercizio](#esercizio): configurazione, rete, lotti e registri su disco, rilascio.
- [Server](#server): struttura del crate, endpoint, ricezione dei file, test.
- [Pagina di invio](#pagina-di-invio): struttura, flusso di invio, sviluppo.

## Esercizio

Come si configura quickshare, come si usa su un portatile con l'hotspot, cosa scrive su disco e come si compila e si rilascia.

### Pagine

- [Configurazione e CLI](#configurazione-e-cli): `config.ini`, opzioni da riga di comando, token di sessione, terminale.
- [Rete](#rete): lo script dell'hotspot, la sicurezza del Wi-Fi e lo script del firewall.
- [Lotti e registri](#lotti-e-registri): cartelle su disco, il registro del lotto e il suo sigillo, spegnimento.
- [Build e rilascio](#build-e-rilascio): build di produzione, pipeline di rilascio, versione e commit nel binario.

### In breve

```
scripts/hotspot.sh start [interfaccia] [--wpa2]   # hotspot WPA3 con il DNS del captive portal
scripts/serve.sh [--config <file>] [--port <porta>]   # avvia quickshare sull'hotspot con il captive portal
quickshare [--config <percorso>] [--bind <ip>] [--port <porta>] [--captive-portal]   # il server, da solo
scripts/hotspot.sh stop             # spegne l'hotspot e toglie il DNS del captive portal
quickshare --version                # versione e commit, es. 0.1.1 (3f2a9c1d0b7e)
quickshare init                     # scrive un config.ini dal template (non sovrascrive)
quickshare openapi                  # stampa lo spec OpenAPI su stdout
```

I percorsi HTTP sono fissi, perché c'è una sola pagina e nessun motivo di montarla altrove:

| Percorso | Contenuto |
| --- | --- |
| `/api/...` | API protetta da token, vedi [Endpoint](#endpoint-ed-errori) |
| `/api/openapi.json` | spec OpenAPI (senza token) |
| `/portal` | la pagina di ingresso del captive portal |
| `/`, `/{*path}` | la pagina (SPA): file inclusi nel binario, con ripiego su `index.html` |
| qualunque percorso con un altro `Host` | con `--captive-portal`, risposta ai controlli di connettività dei telefoni |

## Configurazione e CLI

### config.ini

Il percorso viene da `--config` o dalla variabile `QUICKSHARE_CONFIG` (default `./config.ini`). Il file è facoltativo: se manca valgono i default. `quickshare init` lo scrive dal template `apps/api/config.ini.template` e non sovrascrive un file esistente.

| Chiave | Default | Significato |
| --- | --- | --- |
| `Server.Bind` / `Server.Port` | `127.0.0.1` / `3030` | indirizzo di ascolto; l'IP dell'hotspot (es. `10.42.0.1`) per accettare connessioni dal telefono |
| `Storage.DataPath` | `./data` | cartella dati |
| `Upload.MaxBytes` | `0` | dimensione massima di un file in byte; `0` = nessun limite |
| `Log.Level` | `info` | livello o direttive di filtro; `RUST_LOG`, se presente, ha la precedenza |
| `Log.TimeZone` | fuso del sistema | fuso orario IANA (es. `Europe/Rome`) dell'ora locale scritta accanto a quella UTC nei registri e nel terminale |

I valori sono controllati all'avvio: un `Server.Port` fuori da 0–65535, un `Upload.MaxBytes` negativo o un `Log.TimeZone` che non è un fuso IANA fermano quickshare con un errore che nomina la chiave.

#### Fuso orario

Ogni istante è registrato e confrontato in UTC; il fuso serve solo a mostrare accanto l'ora locale. Si sceglie con `Log.TimeZone`; se la chiave manca o è vuota, quickshare legge una volta all'avvio il fuso IANA del sistema (UTC se non si riesce a determinarlo). Il fuso scelto compare nel terminale (`time_zone` nella riga `session started`) e nell'intestazione di ogni registro, ed è fissato nel lotto quando il lotto viene creato: tutte le righe di uno stesso registro usano lo stesso fuso. L'offset accanto a ogni ora segue l'ora legale di quel fuso nel momento indicato.

### Opzioni da riga di comando

- `--bind` e `--port` hanno la precedenza su `Server.Bind` e `Server.Port`.
- `--captive-portal` attiva il captive portal: quickshare risponde ai controlli di connettività dei telefoni con la pagina di ingresso (vedi [Rete](#rete)). Senza questa opzione quickshare ignora quei controlli e `/api/portal` risponde `ERR_PORTAL_DISABLED`.

`scripts/serve.sh` passa sempre `--bind` con l'IP dell'hotspot e `--captive-portal`: è il modo previsto di avviare quickshare. Lanciare il binario direttamente serve allo sviluppo.

#### Perché Bind ascolta su loopback

Esporre il server sulla rete è una scelta esplicita, che fa `scripts/serve.sh` passando l'IP dell'hotspot: mai `0.0.0.0`, perché sul portatile ci sono altre interfacce (Docker, VPN) e il server deve essere raggiungibile solo dall'hotspot. Se l'indirizzo non esiste l'avvio fallisce con un messaggio esplicito, che distingue una porta già occupata da un indirizzo inesistente.

### Sessione e token

Ogni avvio è una **sessione**, con un token casuale (10 byte, esadecimale) generato all'avvio e mai salvato. Tutte le chiamate API tranne lo spec e quelle del captive portal richiedono `Authorization: Bearer <token>`; il confronto avviene in tempo costante. La pagina legge il token dal parametro `t` dell'URL, che il cliente riceve dalla pagina di ingresso del captive portal o dal QR code stampato nel terminale (nero su bianco con i colori ANSI, così si legge con qualunque tema del terminale). Senza token, o con il token di un avvio precedente, la pagina mostra "Link non valido".

La barriera d'accesso è la password del Wi-Fi; il token separa le sessioni che si succedono sullo stesso hotspot, così un telefono rimasto collegato da una sessione precedente non invia file in quella nuova.

### Terminale

`tracing` su stderr, orari in UTC (`2026-10-13T17:01:22Z`), senza target. All'avvio: versione con commit e hash dell'eseguibile, inizio e token della sessione, indirizzo di ascolto, poi per ogni indirizzo raggiungibile l'URL con il token e il suo QR code (con `0.0.0.0` uno per interfaccia IPv4, esclusi loopback e interfacce virtuali come `docker*`, `br-*`, `veth*`). Durante la sessione: `batch started` (cartella, dispositivo, IP), `file received` per ogni file, `upload not completed` per gli invii interrotti, `batch closed` con numero di file, dimensione e hash del registro, `captive portal accepted` con l'IP di un dispositivo che ha copiato il link dalla pagina di ingresso. Le richieste HTTP sono loggate a livello `debug`.

## Rete

quickshare gira sempre su un hotspot Wi-Fi offerto dal portatile. Due script Linux, distribuiti accanto al binario nell'archivio Linux, gestiscono le parti che dipendono dalla postazione: l'hotspot con la sua risoluzione dei nomi, e il firewall. Il binario non esegue mai `sudo` e non modifica il sistema.

### Hotspot

`scripts/hotspot.sh start [interfaccia] [--wpa2] | stop | stato` crea con NetworkManager una connessione `quickshare-hotspot` in modalità access point (2,4 GHz, IPv4 condiviso, IPv6 disattivato) sulla prima interfaccia Wi-Fi o su quella indicata. L'SSID è `QUICKSHARE` (o `QUICKSHARE_SSID`); l'IP dell'hotspot è `10.42.0.1` (o `QUICKSHARE_HOTSPOT_IP`), fissato nella connessione. La password è fatta di due parole italiane separate da un trattino (es. `barca-riccio`, scelte a caso tra 115 con `/dev/urandom`), facile da dettare, e cambia a ogni avvio.

Stampa SSID, password, sicurezza, IP, il comando di avvio (`scripts/serve.sh`) e, se c'è `qrencode`, il QR code per collegarsi al Wi-Fi.

- Serve `dnsmasq` installato: NetworkManager lo usa per il DHCP e il DNS della connessione condivisa, e senza l'attivazione fallisce con "IP configuration could not be reserved". Lo script lo controlla prima di partire.
- Prima di attivare la connessione lo script scrive con `sudo` la regola `address=/#/<IP dell'hotspot>` in `/etc/NetworkManager/dnsmasq-shared.d/quickshare-portal.conf`: il DNS dell'hotspot risolve qualunque nome sull'IP dell'hotspot, ed è ciò che fa partire il captive portal. `stop`, e un'attivazione fallita, tolgono il file. La regola vale per le connessioni condivise di NetworkManager attivate mentre il file esiste; il DNS del portatile non cambia.
- Il resto non richiede `sudo`: NetworkManager autorizza l'utente della sessione.
- Avviando l'hotspot la scheda Wi-Fi lascia la rete attuale; `stop` elimina la connessione e NetworkManager torna alla rete abituale.
- La connessione si crea con `nmcli con add`, che permette di scegliere sicurezza, PMF, cifrari e indirizzo.

#### Sicurezza del Wi-Fi

Di default l'hotspot è **WPA3-Personal (SAE)** con PMF obbligatorio, solo RSN/CCMP. Con WPA2-PSK chi conosce la password e cattura l'associazione di un telefono può decifrarne tutto il traffico, file e token compresi; con SAE ogni sessione ha chiavi proprie e la password non basta. È la protezione del traffico che la pagina, servita in HTTP, non può dare da sola.

Se la scheda non riesce ad attivare SAE in modalità access point, lo script ripiega su WPA2 e lo segnala; `--wpa2` lo forza per i telefoni senza WPA3 (indicativamente prima di iOS 13 e Android 10). Il QR del Wi-Fi in WPA3 è `WIFI:T:WPA;R:1;…`: `R:1` è il "transition disable" del formato Wi-Fi Alliance e indica ai telefoni che lo capiscono di usare SAE; gli altri lo ignorano.

### Captive portal

Appena si collega a un Wi-Fi, un telefono controlla se c'è internet chiedendo in HTTP un indirizzo noto (`captive.apple.com/hotspot-detect.html` su iOS e macOS, `connectivitycheck.gstatic.com/generate_204` su Android, `www.msftconnecttest.com/connecttest.txt` su Windows). Se la risposta non è quella attesa, apre da solo una finestra con la pagina ricevuta.

Sull'hotspot di quickshare quella richiesta arriva al portatile: il DNS dell'hotspot risolve il nome sull'IP dell'hotspot, e `serve.sh` inoltra la porta 80 a quella di quickshare. quickshare, avviato con `--captive-portal`, risponde con un redirect alla pagina di ingresso `/portal`, che mostra il link della sessione con il pulsante **Copia il link** e l'istruzione di aprirlo in Safari o Chrome. La finestra del captive portal è un browser limitato, non adatto a scegliere i file e a inviarli: per questo la pagina di ingresso non carica nulla e rimanda al browser vero.

Quando il cliente preme Copia il link, il suo dispositivo viene ricordato: da quel momento quickshare risponde ai suoi controlli come farebbe internet, così la finestra si chiude con "Fine" senza che il telefono lasci il Wi-Fi. L'elenco dei dispositivi vale per la sessione e riparte da vuoto a ogni avvio di quickshare, insieme al token. I dettagli lato server sono in [Endpoint ed errori](#endpoint-ed-errori).

Con il captive portal il link con il token arriva a chiunque si colleghi all'hotspot: la barriera d'accesso è la password del Wi-Fi, nuova a ogni avvio dell'hotspot e dettata al cliente. Il token resta e separa le sessioni che si succedono sullo stesso hotspot: un telefono rimasto collegato da una sessione precedente non può inviare file in quella nuova senza ripassare dalla pagina di ingresso.

### Avvio e firewall

`scripts/serve.sh [--config <file>] [--port <porta>]` avvia quickshare sull'hotspot con il captive portal, passandogli le stesse opzioni più `--bind <IP dell'hotspot> --captive-portal`.

- **IP di ascolto.** È sempre l'IP della connessione `quickshare-hotspot` (`nmcli -g IP4.ADDRESS`); se l'hotspot non è attivo lo script si ferma e indica di avviarlo con `scripts/hotspot.sh start`. `--bind` non è ammesso e `Server.Bind` viene ignorato. La porta viene da `--port`, poi da `Server.Port`, poi `3030`.
- **Firewall.** Se firewalld è attivo, lo script trova l'interfaccia dell'hotspot e la sua zona (`firewall-cmd --get-zone-of-interface`, o la zona di default) e, solo in quella zona e solo a runtime (senza `--permanent`):
  - apre la porta di quickshare (`--add-port=<porta>/tcp`);
  - inoltra la porta 80 a quella di quickshare (`--add-forward-port=port=80:proto=tcp:toport=<porta>`), dove arrivano i controlli dei telefoni.
  Una regola che c'era già non viene toccata.
- **Senza firewalld** il sistema non filtra la porta di quickshare, e lo script inoltra la porta 80 con una tabella nftables propria, `ip quickshare`, con un solo redirect sull'interfaccia dell'hotspot (`iifname <interfaccia> tcp dport 80 redirect to :<porta>` nella catena `prerouting` di tipo `nat`). Se manca anche `nft`, lo script avvisa che il captive portal non si apre da solo: il link resta raggiungibile dal QR code del terminale.

Quando quickshare termina (Ctrl+C) un `trap` su `EXIT` toglie le regole di firewalld o la tabella nftables.
- Il binario si prende da `QUICKSHARE_BIN`, altrimenti dalla cartella dello script, poi `quickshare` nel `PATH`, poi `./quickshare`.

Una regola runtime sopravvissuta a un crash sparisce comunque al riavvio di firewalld, la tabella nftables al successivo avvio di `serve.sh` (che la ricrea da zero) o al riavvio; un file del DNS rimasto dopo un crash dell'hotspot sparisce al successivo `scripts/hotspot.sh stop`.

## Lotti e registri

### Layout su disco

```
data/                              # Storage.DataPath
  2026_10_13_17_01_22/             # un lotto: YYYY_MM_DD_HH_MM_SS in UTC
    quickshare.log                 # registro del lotto
    report.pdf
    report (1).pdf                 # stesso nome ricevuto due volte
  2026_10_13_17_01_22_2/           # secondo lotto iniziato nello stesso secondo
```

- Un **lotto** è il gruppo di file inviati con una pressione di Carica. La pagina crea il lotto (`POST /api/batches`), che apre la cartella e il registro, invia i file uno per uno, poi lo chiude. Il nome della cartella è l'ora di inizio in UTC, come tutti gli orari dei registri; l'id del lotto nell'API è il nome della cartella.
- I nomi dei file arrivano dal browser e vengono ripuliti: resta solo l'ultimo componente del percorso, senza caratteri di controllo o riservati su Windows, senza punti iniziali o finali (un nome rimasto vuoto diventa `file`), al massimo 200 byte con l'estensione conservata. Un file non sovrascrive mai un altro: se il nome esiste già si aggiunge ` (n)` prima dell'estensione, riservando il nome con `create_new`.

### Il registro del lotto

`quickshare.log`, testo semplice. Gli orari sono in UTC seguiti dall'ora locale con il suo offset, nel fuso dichiarato nell'intestazione (vedi [Fuso orario](#configurazione-e-cli)):

```
QuickShare 0.1.1 (3f2a9c1d0b7e)
executable sha256: 9ae31d457817135390c6bce7ca824167d2dfff41d56ce5923493d28b0617695c
session started:   2026-10-13T17:01:12Z (2026-10-13 19:01:12 +02:00)
session token:     b2e92d97ff78fcba8396
time zone:         Europe/Rome
batch started:     2026-10-13T17:01:22Z (2026-10-13 19:01:22 +02:00)
device:            smartphone · iPhone 17.5 · Safari 17.5
ip:                10.42.0.23
user agent:        Mozilla/5.0 (iPhone; ...)

[2026-10-13T17:01:30Z (2026-10-13 19:01:30 +02:00)] report (1).pdf
  original:   report.pdf
  size:       1.2 MB (1234567 bytes)
  sha256:     9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08
  device:     smartphone · iPhone 17.5 · Safari 17.5
  ip:         10.42.0.23
  user agent: Mozilla/5.0 (iPhone; ...)

[2026-10-13T17:02:10Z (2026-10-13 19:02:10 +02:00)] upload not completed, partial file deleted: video.mp4

[2026-10-13T17:02:11Z (2026-10-13 19:02:11 +02:00)] batch closed: 1 files, 1.2 MB (1234567 bytes)
log sha256 (all previous lines): c3c51f0c89cb39e22de8f116cc262848afbe3492b33dfd373b59587f4791f17c
```

- L'intestazione riporta versione e commit del binario, l'hash dell'eseguibile in esecuzione, inizio e token della sessione, il fuso orario delle ore locali, inizio del lotto e chi l'ha avviato.
- `original` compare solo se il file è stato rinominato. `device` è ricavato dallo user agent (crate `woothee`: categoria, sistema operativo, browser), `unknown` se non si riconosce nulla.
- Un invio interrotto (rete, schermo bloccato, file oltre il limite durante lo stream) lascia una riga `upload not completed` e il file parziale viene cancellato.
- Alla chiusura (dalla pagina a fine invio, oppure per tutti i lotti ancora aperti allo spegnimento) si scrive il riepilogo e, come ultima riga, lo SHA-256 di tutto ciò che precede, stampato anche nel terminale. Verifica: `head -n -1 quickshare.log | sha256sum`. Un lotto chiuso non accetta altri file (`ERR_BATCH_NOT_FOUND`).

### Spegnimento

Ctrl+C (o SIGTERM) smette di accettare connessioni e aspetta fino a 5 secondi gli upload in corso; quelli ancora aperti dopo vengono interrotti e i loro file parziali cancellati. Poi chiude tutti i lotti aperti, sigillandone i registri, e scrive `session closed`. Se un registro non si riesce a sigillare, l'errore viene loggato con la cartella del lotto e quickshare esce con errore dopo aver provato tutti i lotti.

## Build e rilascio

### Build di produzione

`scripts/build.mjs` (`npm run build`) fa la build da zero: cancella `apps/web/dist`, compila il server per la piattaforma della build, ne prende lo spec (`quickshare openapi`) per generare il client orval, compila la pagina, poi ricompila il crate per la piattaforma di destinazione così da includere la pagina aggiornata. Il binario è in `apps/api/target/release/` (o `target/<triple>/release/`).

### Pipeline di rilascio

`.gitea/workflows/release.yml` parte al push di un tag `v<versione>`, che deve coincidere con `version` di `apps/api/Cargo.toml` (unica fonte della versione). Tre job compilano in parallelo e allegano il proprio archivio alla release Gitea del tag (`scripts/publish-gitea-release.sh`, idempotente: un asset con lo stesso nome viene sostituito).

| Job | Dove | Target | Archivio |
| --- | --- | --- | --- |
| `build-linux` | container `quickshare-ci-linux` | `x86_64-unknown-linux-musl` (statico) | `quickshare-<versione>-linux-x86_64.tar.gz`, con `serve.sh` e `hotspot.sh` |
| `build-windows` | container `quickshare-ci-windows` | `x86_64-pc-windows-msvc` con cargo-xwin | `quickshare-<versione>-windows-x86_64.zip` |
| `build-macos` | runner self-hosted `macos-arm64`, senza container | arm64 nativo | `quickshare-<versione>-macos-arm64.tar.gz` |

- `scripts/package-release.sh <binario> <piattaforma>` crea l'archivio in `build/<piattaforma>/`. Gli script stanno solo nell'archivio Linux, accanto al binario, perché usano NetworkManager, firewalld o nftables e `ip`.
- Ogni job esegue `git config --global --add safe.directory` prima della build: nei container il checkout ha un proprietario diverso, git rifiuterebbe il repository e `build.rs` scriverebbe `unknown` al posto del commit.
- Le immagini dei container (`docker/ci-*.Dockerfile`: Ubuntu, Node, Rust stable con i target) sono costruite e pubblicate nel registry di Gitea da `.gitea/workflows/build-images.yml` quando cambiano i Dockerfile, con il secret `REGISTRY_TOKEN`.

#### Build in locale con l'immagine CI

Per provare l'archivio Linux senza passare da Gitea (`.tmp/` è ignorata da git):

```sh
docker build -t quickshare-ci-linux -f docker/ci-linux-build.Dockerfile docker
rsync -a --delete --exclude node_modules --exclude target --exclude dist --exclude apps/web/src/api \
  --exclude .tmp --exclude build --exclude data --exclude config.ini ./ .tmp/src/
docker run --rm -v "$PWD/.tmp/src:/work" -w /work quickshare-ci-linux bash -c '
  git config --global --add safe.directory /work && npm ci &&
  npm run build -- --target x86_64-unknown-linux-musl &&
  bash scripts/package-release.sh apps/api/target/x86_64-unknown-linux-musl/release/quickshare linux-x86_64 &&
  chown -R '"$(id -u):$(id -g)"' /work'
tar -xzf .tmp/src/build/linux-x86_64/quickshare-*-linux-x86_64.tar.gz -C .tmp
```

La copia in `.tmp/src` evita che il container, che lavora come root, lasci file di root in `node_modules` e `target` del repository.

### Versione e commit

`build.rs` legge il commit con `git rev-parse --short=12 HEAD` e aggiunge `-dirty` se `git status --porcelain` non è vuoto (`unknown` fuori da un repository o prima del primo commit). La versione completa (`0.1.1 (3f2a9c1d0b7e)`) compare in `--version`, nel terminale, nei registri e nel piè di pagina della pagina.

Lo script di build ricompila sempre il crate, quindi il commit (e il `-dirty`) di un binario di produzione è sempre esatto; in sviluppo il build script si riesegue solo quando cambiano `.git/HEAD` o `.git/index`.

Per un uso come prova: binario compilato da un commit pulito, hash dell'eseguibile nel verbale (lo stesso che compare nell'intestazione di ogni registro), sorgente e test disponibili.

## Server

`apps/api` è il crate Rust `quickshare` (edizione 2024): Axum 0.8 su tokio, utoipa per lo spec OpenAPI, rust-embed per la pagina, sha2 per gli hash, qrcode per il QR nel terminale, woothee per descrivere i dispositivi.

### Pagine

- [Endpoint ed errori](#endpoint-ed-errori): l'API, il controllo del token e i codici di errore.
- [Ricezione dei file](#ricezione-dei-file): lotti, componenti con ciclo di vita, come un file arriva su disco, come si serve la pagina.
- [Test](#test): come si testa il server.

### Struttura

```
src/
  main.rs                       # CLI o avvio del server
  app.rs                        # init (config + sessione) e start (listener, URL e QR, spegnimento)
  app/state.rs                  # AppState: un solo Arc con configurazione, sessione e lotti aperti
  cli.rs, cli/{init,openapi}.rs
  core/
    app_config.rs               # lettura e controllo di config.ini (facoltativo), API_PATH
    session.rs                  # token, inizio, hash dell'eseguibile
    version.rs                  # VERSION = versione (commit), dal build script
    error_code.rs               # ErrorCode (ERR_*) ed ErrorDto
    action_error.rs             # errori delle azioni → risposta HTTP
    logging.rs                  # tracing su stderr
  features/
    panel/                      # la pagina inclusa nel binario
      controllers/, libs/, constants.rs
      panel_assets.rs           # file inclusi e index.html preparato una volta sola
    portal/                     # captive portal: controlli di connettività e pagina di ingresso
      actions/, controllers/, dtos/, libs/, constants.rs
      middlewares/captive_portal.rs
      portal_clients.rs         # dispositivi che hanno copiato il link (ciclo di vita)
    uploads/                    # lotti e ricezione dei file
      actions/                  # una funzione per file
      controllers/, dtos/, types/, constants.rs
      libs/                     # funzioni pure di questo dominio
      middlewares/require_token.rs
      batch.rs, open_batches.rs, partial_file.rs   # componenti con ciclo di vita
  libs/                         # funzioni pure generiche, una per file
  openapi.rs                    # ApiDoc
  router/                       # router, rotte /api
  tests/                        # test dal router e dal caricamento della configurazione
```

### Livelli

- `core/` è infrastruttura e non dipende da nessuna feature. La sessione contiene solo ciò che identifica un avvio: token, ora di inizio, hash dell'eseguibile.
- `app/state.rs` tiene lo stato dell'applicazione dietro un solo `Arc`, così clonarlo (Axum lo fa per ogni layer ed extractor) costa un incremento di contatore. Contiene la configurazione, la sessione, il registro dei lotti aperti della feature `uploads` e quello dei dispositivi del captive portal della feature `portal`.
- Le **azioni** sono `async fn nome(…) -> Result<T, ActionError>`, una per file, e ricevono `&AppState` quando servono configurazione, sessione o lotti aperti. Sono l'unico codice che costruisce un `ActionError`.
- I **controller** estraggono l'input, chiamano una sola azione e trasformano il risultato in risposta. IP e user agent arrivano con l'extractor `Uploader` (`FromRequestParts`, da `ConnectInfo` e dall'header `User-Agent`).
- Le **lib** sono funzioni pure, una per file: in `features/<feature>/libs/` quando appartengono a un dominio, in `src/libs/` quando sono generiche (nomi di file, formattazione dei byte, orari, URL, confronto in tempo costante, disegno del QR).
- Il server non manda mai testo da mostrare: solo codici `ERR_*`, che la pagina traduce.

## Endpoint ed errori

### Endpoint

Tutti gli endpoint richiedono `Authorization: Bearer <token>`, tranne `GET /api/openapi.json` e i due del captive portal. Il middleware `require_token` confronta il token in tempo costante e risponde da sé `401` con `ERR_INVALID_TOKEN`, perché è un controllo di solo trasporto.

| Endpoint | Effetto |
| --- | --- |
| `GET /api/session` | `204` se il token è valido: la pagina lo usa per mostrare subito "Link non valido" |
| `POST /api/batches` | crea il lotto (cartella e intestazione del registro), `201` con `BatchDto { id }` |
| `POST /api/batches/{id}/files` | `multipart/form-data` con il campo `file`, un file per richiesta; `201` con `ReceivedFileDto` (`name` effettivo su disco, `size`, `sha256`) |
| `POST /api/batches/{id}/close` | chiude il lotto e sigilla il registro con il suo hash, `204` |
| `GET /api/portal` | senza token; con il captive portal attivo `200` con `PortalDto { url }`, il link della sessione (`http://<bind>:<porta>/?t=<token>`) |
| `POST /api/portal/accept` | senza token; ricorda l'IP del dispositivo che ha copiato il link, `204` |

I lotti aperti stanno in memoria, indicizzati per id (il nome della cartella): un id che non è un lotto aperto dà `404`, quindi un id non diventa mai un percorso su disco.

### Captive portal

La feature `portal` risponde ai controlli di connettività dei telefoni quando quickshare è avviato con `--captive-portal` (vedi [Rete](#rete)).

- Il middleware `captive_portal` avvolge tutto il router. Una richiesta il cui header `Host` non è l'indirizzo di ascolto (`Server.Bind`, senza la porta) è un controllo di connettività o una richiesta di un'app verso internet. Se il dispositivo non ha ancora copiato il link riceve `303` verso `http://<bind>:<porta>/portal`; se l'ha copiato riceve la risposta che il sistema operativo si aspetta da internet: la pagina `Success` di Apple per `/hotspot-detect.html` e `/library/test/success.html`, `Microsoft Connect Test` e `Microsoft NCSI` per i controlli di Windows (lib `connectivity_check_body`), `204` per tutto il resto, compreso `generate_204` di Android. Le richieste con il proprio `Host`, o senza `Host`, passano oltre.
- `PortalClients`, componente con ciclo di vita della feature tenuto in `AppState`, è l'insieme degli IP che hanno copiato il link; vale per la sessione e riparte vuoto a ogni avvio.
- `/portal` è servito dalla pagina inclusa come ogni altro percorso senza estensione; la pagina riconosce il percorso e mostra la pagina di ingresso al posto di quella di invio.
- Senza `--captive-portal` il middleware lascia passare tutto e i due endpoint rispondono `404` con `ERR_PORTAL_DISABLED`.

### Spec OpenAPI

Ogni handler ha un `#[utoipa::path]` con `operation_id` (la funzione del client generato) e `tag` (il file del client generato) ed è elencato in `openapi.rs`; lo spec è servito su `/api/openapi.json` con `/api` come server.

### Errori

I codici stanno in `core/error_code.rs`; il corpo è `{ "code": "ERR_..." }`. Ogni codice è tradotto nei file di lingua della pagina sotto `errors.*`.

| Codice | Status | Quando |
| --- | --- | --- |
| `ERR_INVALID_TOKEN` | 401 | token assente o diverso da quello della sessione |
| `ERR_BATCH_NOT_FOUND` | 404 | lotto inesistente o già chiuso |
| `ERR_FILE_MISSING` | 400 | nessun campo `file` nella richiesta |
| `ERR_UPLOAD_INTERRUPTED` | 400 | lo stream multipart si è interrotto |
| `ERR_FILE_TOO_LARGE` | 400 | il file supera `Upload.MaxBytes` |
| `ERR_PORTAL_DISABLED` | 404 | endpoint del captive portal con quickshare avviato senza `--captive-portal` |
| `ERR_INTERNAL` | 500 | errore di I/O; la causa è loggata come `error` e non esce mai dal server |

`ActionError` ha tre varianti: `NotFound(ErrorCode)` (404), `LogicViolation(ErrorDto)` (400, costruita con `ActionError::logic(codice)`) e `Internal(ErrorDto)` (500, costruita con `ActionError::internal(causa)`, che logga la causa). Un file oltre il limite è un input valido rifiutato dalla regola configurata, quindi una violazione logica; la lib della feature `upload_error_code` distingue il superamento del limite del corpo (`ERR_FILE_TOO_LARGE`) da ogni altra interruzione dello stream (`ERR_UPLOAD_INTERRUPTED`), e le azioni che leggono il multipart costruiscono l'errore a partire da lì.

## Ricezione dei file

### Componenti con ciclo di vita

Stanno nella radice della feature `uploads`, fuori da `types/`, perché possiedono risorse e comportamento e non sono semplici definizioni:

- `Batch`: la cartella del lotto e il suo registro, aperto in append, con i contatori di file e byte protetti da un mutex. `Batch::open` crea il registro in una cartella già esistente; scrive le voci e, alla chiusura, il piè di pagina e l'hash delle righe precedenti; dopo la chiusura rifiuta altre voci.
- `OpenBatches`: il registro dei lotti aperti, un mutex attorno a una mappa da id ad `Arc<Batch>`, con `insert`, `get`, `remove` e `drain`. Sta in `AppState`.
- `PartialFile`: guard sul file in scrittura che, al `drop`, lo cancella e lo annota nel registro, se non è stato disattivato con `keep`.

Anche la feature `panel` ne ha uno, `panel_assets.rs`: i file di `apps/web/dist` inclusi con rust-embed e l'`index.html` con la versione inserita, preparato una volta sola al primo uso.

### Creazione di un lotto

`create_batch` chiede a `create_batch_directory` una cartella nuova: prova il nome dell'ora di inizio in UTC (`batch_folder_name`), poi lo stesso nome con `_2`, `_3`… finché `create_dir` riesce, così due lotti iniziati nello stesso secondo non condividono mai la cartella. Poi apre il `Batch`, scrive l'intestazione del registro, lo registra in `OpenBatches` e lo restituisce.

### Ricezione di un file

`receive_file` trova il lotto aperto (`404` se manca) e il campo multipart `file` (`400 ERR_FILE_MISSING` se assente), poi passa a `save_file`:

1. `create_unique_file` riserva il nome ripulito con `create_new`, numerandolo ` (n)` se è già preso.
2. Il nuovo file è protetto da un `PartialFile`.
3. `write_field` legge il campo a blocchi e li scrive su disco con un `BufWriter`, aggiornando lo SHA-256 nello stesso passaggio, poi chiama `sync_all`. Il file non passa mai per intero dalla memoria.
4. `record_received_file` scrive la voce nel registro e aggiorna i contatori sotto lo stesso lock che segna il lotto come chiuso, così nulla finisce dopo la riga del sigillo; un file che completa dopo la chiusura viene rifiutato con `ERR_BATCH_NOT_FOUND` e cancellato.
5. Solo a quel punto il guard viene disattivato.

Se la richiesta fallisce o il suo future viene abbandonato (connessione caduta, spegnimento), il `PartialFile` cancella il file al `drop` e il registro riceve la riga `upload not completed`. L'IP viene da `ConnectInfo` (indirizzi IPv4 mappati su IPv6 normalizzati), il dispositivo dallo user agent.

Il limite di dimensione (`Upload.MaxBytes`) è un `DefaultBodyLimit` sulla sola rotta di invio; con `0` il limite predefinito di Axum (2 MB) è disattivato. Con `Content-Length` noto e oltre il limite, la richiesta è rifiutata prima di creare il file.

### Chiusura

`close_batch` toglie il lotto da `OpenBatches` e chiama `finish_batch`, che scrive il riepilogo e la riga con l'hash. Allo spegnimento `close_all_batches` svuota il registro e chiude ogni lotto, loggando la cartella di quelli che falliscono e restituendo l'errore dopo averli provati tutti.

### Servire la pagina

Il controller di ripiego della feature `panel` serve la pagina inclusa. Con `allow_missing` il crate compila anche senza la build della pagina e `/` risponde `404`. Nelle build di debug i file sono letti da disco a runtime, in quelle di release sono nel binario.

- I file sotto `assets/` hanno `Cache-Control: public, max-age=31536000, immutable`, tutto il resto `no-cache`.
- Un percorso senza estensione che non corrisponde a nessun file riceve `index.html`; un file mancante con estensione, o qualunque percorso sotto `/api`, riceve `404`.
- `index.html` contiene `<meta name="quickshare-version">` con la versione completa (`VERSION`, con il commit), che la pagina mostra nel piè di pagina.

## Test

`cargo test` in `apps/api`. Il comportamento si verifica dai punti d'ingresso reali, senza mock del codice.

### Test sul router

`tests/support.rs` costruisce un `AppState` con `app::init` (con un hash dell'eseguibile fittizio) su una cartella temporanea e chiama il router con `tower::ServiceExt::oneshot`, con `MockConnectInfo` per l'IP e lo user agent di un iPhone.

- `router_uploads_flow`
  - token assente o errato rifiutato, token valido accettato;
  - una cartella per lotto con il nome giusto;
  - un file salvato con il suo hash e la sua voce di registro (intestazione con token, sessione e fuso, dimensione, dispositivo, IP, orari UTC e locali che indicano lo stesso istante nel fuso configurato, `Asia/Kolkata` nei test);
  - la chiusura sigilla il registro con un hash verificabile delle righe precedenti, e il lotto non è più utilizzabile;
  - nomi duplicati numerati prima dell'estensione, anche con più estensioni o senza;
  - nomi ripuliti (percorsi Windows, caratteri riservati, solo punti, vuoti) e nomi lunghi accorciati conservando l'estensione;
  - nomi che tentano di uscire dalla cartella del lotto, lotti sconosciuti, richiesta senza file;
  - file oltre il limite rifiutato e non conservato;
  - invio interrotto rifiutato con `ERR_UPLOAD_INTERRUPTED`, file parziale cancellato e annotato nel registro;
  - dimensioni nel registro con unità binarie, dispositivo non riconosciuto registrato come `unknown`.
- `router_panel`: spec OpenAPI servito, `404` per percorsi API sconosciuti e asset mancanti.
- `router_portal` (con `portal_test_app`, che attiva il captive portal):
  - senza captive portal i controlli di connettività non vengono intercettati e gli endpoint del portale rispondono `ERR_PORTAL_DISABLED`;
  - i controlli di iOS, Android e Windows ricevono il redirect alla pagina di ingresso finché il dispositivo non copia il link, poi la risposta che si aspettano da internet;
  - `GET /api/portal` restituisce il link con il token della sessione;
  - le richieste a quickshare con il suo indirizzo passano oltre.

### Test della configurazione

`tests/config.rs` chiama `AppConfig::load` su un `config.ini` temporaneo: default quando il file manca, `Upload.MaxBytes = 0` come assenza di limite, `Server.Port` fuori intervallo, `Upload.MaxBytes` negativo e `Log.TimeZone` non IANA rifiutati, `Log.TimeZone` letto per nome. `AppConfig::load` è il punto d'ingresso della configurazione; passare dal binario aggiungerebbe solo un processo da avviare.

## Pagina di invio

`apps/web` è la pagina di invio: React 19 + TypeScript, Vite (con React Compiler), Tailwind 4, componenti shadcn (stile `new-york`), TanStack Query, axios, client generato da orval, Redux Toolkit (lingua), i18next (italiano e inglese), react-hot-toast, hash-wasm. C'è una sola pagina, quindi non ci sono router, form né tabelle.

### Pagine

- [Flusso di invio](#flusso-di-invio): selezione, hash, invio, verifica, errori.
- [Sviluppo](#sviluppo): avviare la pagina in locale e rigenerare il client.

### Struttura

```
src/
  main.tsx, index.css
  app/
    root.tsx                         # provider: QueryClient, tema, Redux, toaster
    features/portal/
      portal.page.tsx                # pagina di ingresso del captive portal (/portal)
    features/uploads/
      uploads.page.tsx               # controllo del token, zona di scelta, selezione, lotti
      components/                    # file-drop-zone, selection-panel, batch-panel, file-card,
                                     # upload-status-badge, invalid-link
      hooks/use-uploads.hook.ts      # selezione, coda degli hash, invio dei lotti
      utils/                         # compute-sha256, tracked-file
  api/                               # GENERATO da orval, mai modificato a mano, non versionato
  assets/quickshare-icon.svg
  components/                        # header, progress-bar, app-version, switch di tema e lingua; ui/ = shadcn
  contexts/                          # theme-context.ts (tipi e contesto), theme-provider.tsx
  hooks/use-theme.hook.ts
  core/                              # http.ts (axios con il token, mutator orval), app-config.ts (versione, token da ?t=), i18n.ts
  store/                             # Redux Toolkit: slice language
  lib/                               # formattazione, errori, utils, lingua e tema
  resources/locales/{it,en}.json
```

### Token e versione

`AppConfig.Token` è il parametro `t` dell'URL; l'istanza axios lo manda come `Authorization: Bearer`. All'apertura la pagina chiama `GET /session` (`useCheckSession`): finché risponde mostra uno spinner, e se fallisce mostra "Link non valido" al posto della pagina. `AppConfig.Version` viene dal meta `quickshare-version` che il server inserisce in `index.html`.

### Pagina di ingresso del captive portal

Quando il percorso è `/portal` (`AppConfig.Portal`), `root.tsx` mostra la pagina di ingresso al posto di quella di invio. È la pagina che il telefono apre da solo nella finestra del captive portal (vedi [Rete](#rete)): chiede il link della sessione con `useGetPortal`, lo mostra selezionabile e spiega di aprirlo in Safari o Chrome, perché la finestra del captive portal non è adatta a scegliere e inviare file.

Il pulsante **Copia il link** copia il link e chiama `acceptPortal`, che fa rispondere "c'è internet" ai controlli successivi del dispositivo, così la finestra si chiude senza che il telefono lasci il Wi-Fi. La copia usa `lib/copy-text.ts`: gli appunti del browser esistono solo nei contesti sicuri, e la pagina è su `http://<ip>`, quindi la copia passa per un campo di testo nascosto e `document.execCommand('copy')`. Se non riesce, la pagina indica di tenere premuto sul link per copiarlo; la chiamata ad `acceptPortal` parte in ogni caso.

### Lingua e tema

- La lingua parte da quella salvata in `localStorage` (chiave `language`), altrimenti da quella del browser (`it` per i browser in italiano, `en` negli altri casi). Sta nello slice Redux `language`; `setLanguage` la salva, cambia la lingua di i18next e aggiorna lo slice in un punto solo, e `clearLanguage` torna alla lingua del browser. Cambiare lingua aggiorna anche `lang` del documento.
- Il tema (chiaro, scuro, sistema) sta in `ThemeProvider`, un context React, per un'eccezione concordata alla regola che mette lo stato condiviso in Redux: è lo schema di shadcn e spostarlo non porterebbe vantaggi a una pagina sola. Si salva in `localStorage` (chiave `theme`), segue la preferenza del sistema quando è impostato su sistema, e applica la classe `dark`, `data-theme` e il meta `theme-color`.

### Identità

I colori vengono dall'icona: primario blu `#2f6fe0` (`#6c9cff` nel tema scuro), inchiostro `#16181d`, fondo scuro `#14161a`, neutri freddi. Il logotipo nell'header è il testo `quickshare` in Space Grotesk 600 con `tracking-tight` (`@fontsource/space-grotesk`, `font-display`) accanto a `assets/quickshare-icon.svg`; i file `logo-*.svg` non si usano nella pagina perché un SVG caricato come immagine non vede i font della pagina.

`public/` contiene le icone (`favicon.svg` con tratti ispessiti per 16/32 px, PNG 16/32/48, `apple-touch-icon.png`, icone PWA normali e maskable) e `site.webmanifest`, tutti con percorsi relativi. Gli SVG originali (con i metadati C2PA) stanno nella cartella `assets/` del repository, usati dal README.

## Flusso di invio

### Selezione e invio

I file si scelgono dal pulsante o trascinandoli sulla zona e diventano **file selezionati**, che restano modificabili: se ne possono aggiungere altri, toglierne uno (X) o svuotare la selezione. Nulla parte finché non si preme **Carica**. Allora la pagina crea un lotto sul server, sposta i file selezionati nel pannello del lotto ("Invio delle 19:01:22") e li invia uno alla volta con `uploadFile` di orval, passando `onUploadProgress` di axios per la barra di ogni file. Alla fine chiude il lotto, anche se qualche invio è fallito; se la chiusura fallisce, un toast avvisa che il registro verrà sigillato alla chiusura di quickshare.

I file partono uno alla volta perché sulla rete di un hotspot invii paralleli non vanno più veloci e rendono l'avanzamento meno leggibile. Mentre un lotto è in corso si può preparare la selezione successiva, ma Carica resta disattivato.

Alla fine di ogni lotto un toast riporta quanti file sono arrivati.

### Hash

Lo SHA-256 parte appena un file è selezionato, in una coda sequenziale indipendente dall'invio, con hash-wasm che legge blocchi da 8 MiB (`File.slice`), così un file di qualche GB non viene mai caricato in memoria (Safari su iOS chiuderebbe la pagina). Un file tolto prima che il suo hash parta esce dalla coda.

Avanzamento, risultato e fallimento di un hash valgono per tutte le voci dello stesso `File` che non hanno ancora un hash, così un file riprovato mentre il suo hash è in corso mostra lo stesso avanzamento.

Non si usa `crypto.subtle` perché esiste solo nei contesti sicuri (HTTPS o `localhost`), e il cliente apre la pagina su `http://<ip>`; per lo stesso motivo gli id sono un contatore e non `crypto.randomUUID`.

### Verifica

A invio completato, l'hash restituito dal server viene confrontato con quello calcolato nel browser: il badge dice "Inviato e verificato" se coincidono, "Impronta diversa" se no, "Inviato" se l'hash locale non è ancora pronto.

### Errori e Riprova

Un invio fallito mostra l'errore tradotto (`errors.<codice>`) e un pulsante Riprova che rimette il file tra i selezionati con l'hash già calcolato: sarà inviato in un nuovo lotto, perché quello precedente è chiuso. Se l'hash di quel file era fallito, Riprova lo rimette in coda per calcolarlo di nuovo.

### Pagina aperta

Durante un lotto il pannello avvisa di tenere lo schermo acceso e la pagina aperta: se iOS blocca lo schermo o si cambia app, Safari interrompe l'invio e non c'è ripresa. Il Wake Lock del browser non è utilizzabile perché richiede HTTPS. Finché un lotto è in corso, chiudere la pagina chiede conferma (`beforeunload`).

## Sviluppo

Si avviano `npm run dev:api` e `npm run dev:web`; la pagina è su `http://localhost:5176/` (il dev server ascolta anche sulla rete, per provare da un telefono). L'URL deve contenere il token: `http://localhost:5176/?t=<token mostrato dal server>`.

### Variabili

Dall'ambiente o da `apps/web/.env.local` (modello in `.env.local.example`):

| Variabile | Default | Uso |
| --- | --- | --- |
| `APP_LOCAL_PORT` | `5176` | porta del dev server |
| `API_URL` | `http://localhost:3030` | destinazione del proxy di `/api` e sorgente dello spec per orval |

### Client generato

`src/api/` non è versionato: dopo un clone va generato una prima volta con `npm run api-gen` a server avviato, oppure con `OPENAPI_SPEC=<file>` prodotto da `quickshare openapi`. Si rigenera dopo ogni modifica a endpoint o DTO e non si modifica mai a mano.

### Build e versione

Il build usa `base: './'`. In produzione la versione arriva dal meta inserito dal server; in sviluppo il plugin in `vite.config.ts` la legge da `Cargo.toml` (senza commit).

### Verifiche

`npx tsc -b` e `npm run lint` in `apps/web`; `npm run format` dalla radice del repository.
