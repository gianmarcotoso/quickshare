# Avvio rapido

Dalla prima installazione al primo file ricevuto, su un portatile Linux.

## 1. Requisiti

- Linux con **NetworkManager** e una scheda Wi-Fi che supporti la modalità access point.
- **dnsmasq**, usato da NetworkManager per l'hotspot: `sudo pacman -S dnsmasq` (o `sudo apt install dnsmasq-base`).
- **firewalld** oppure **nftables** (`nft`), per far aprire da solo il captive portal; senza nessuno dei due il cliente deve inquadrare il QR del terminale.
- **sudo**: gli script lo chiedono per la regola DNS dell'hotspot e per aprire il firewall.
- Facoltativo: **qrencode**, per mostrare il QR code del Wi-Fi.

## 2. Installazione

Scaricare dalla pagina delle release l'archivio Linux (`quickshare-<versione>-linux-x86_64.tar.gz`) ed estrarlo:

```sh
tar xzf quickshare-<versione>-linux-x86_64.tar.gz
cd quickshare-<versione>-linux-x86_64
```

Contiene il binario `quickshare` e gli script `hotspot.sh` e `serve.sh`, già pronti all'uso.

In alternativa si compila dai sorgenti (servono Node e Rust) e si usano gli script in `scripts/`:

```sh
npm install
npm run build       # binario in apps/api/target/release/quickshare
```

La configurazione è facoltativa. Per cambiare cartella di destinazione, porta, dimensione massima o fuso orario dei registri, `./quickshare init` crea un `config.ini` da modificare.

## 3. Una sessione

**Avviare l'hotspot**

```sh
./hotspot.sh start
```

Stampa SSID, password (due parole, nuove a ogni avvio) e il QR code del Wi-Fi. Per i telefoni che non supportano WPA3 si usa `./hotspot.sh start --wpa2`. Mentre l'hotspot è attivo il portatile non è collegato alla sua rete abituale.

**Avviare quickshare**

```sh
./serve.sh
```

Apre il firewall per la durata della sessione e stampa il link della pagina con il suo QR code. Se l'hotspot non è attivo lo script si ferma.

**Lato cliente**

1. Il cliente inquadra il QR del Wi-Fi, o inserisce la password, e si collega.
2. Il telefono apre da solo una pagina con il link della sessione: il cliente preme **Copia il link** e lo apre in Safari o Chrome. Se la pagina non compare, inquadra il QR code del terminale.
3. Sceglie i file e preme **Carica**. Ogni file mostra *Inviato e verificato* quando l'impronta calcolata sul telefono coincide con quella del computer.

I file da inviare devono essere salvati sul telefono, per esempio una chat esportata in *File*. Durante l'invio lo schermo deve restare acceso.

**Chiudere**

```sh
Ctrl+C              # ferma quickshare, sigilla i registri e richiude il firewall
./hotspot.sh stop   # spegne l'hotspot e riconnette la rete abituale
```

## 4. Dove sono i file

Ogni pressione di *Carica* crea una cartella `data/AAAA_MM_GG_HH_MM_SS/` con i file ricevuti e il registro `quickshare.log`. L'ultima riga del registro è il suo sigillo; per verificarlo:

```sh
head -n -1 quickshare.log | sha256sum   # deve coincidere con l'ultima riga
```

## Problemi frequenti

| Sintomo | Cosa fare |
| --- | --- |
| `dnsmasq non installato` | installare dnsmasq e riavviare l'hotspot |
| WPA3 non attivabile, ripiego su WPA2 | normale con alcune schede; nessuna azione |
| il telefono non trova la rete | riavviare con `./hotspot.sh start --wpa2` |
| `l'hotspot ... non è attivo` all'avvio di `serve.sh` | lanciare prima `./hotspot.sh start` |
| la pagina del captive portal non si apre | verificare che `serve.sh` abbia scritto «Porta 80/tcp inoltrata…» all'avvio; intanto usare il QR del terminale |
| "Link non valido" sulla pagina | il link è di una sessione precedente: riaprirlo dalla pagina di ingresso o dal QR attuale |
