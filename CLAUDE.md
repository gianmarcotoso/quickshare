# CLAUDE.md

QuickShare — un binario Rust che serve una pagina web da cui un cliente, collegato alla stessa rete (tipicamente l'hotspot del laptop), invia uno o più file. Stesso stack e stesse convenzioni di Chemistry (`../chemistry`). Principio guida: **less is more** — una sola modalità per fare una cosa, niente funzionalità speculative.

Documentazione e ledger stanno su **Admiral** (progetto `quickshare`), in italiano: leggere la documentazione con `docs_toc` / `docs_read` prima di lavorare in un'area e aggiornarla nello stesso lavoro; la storia delle decisioni con `ledger_read` / `ledger_add`. `DOCS.md` nella radice è la copia locale della documentazione, generata da Admiral (`docs_sync` nella cartella `docs/`, poi le pagine unite in un solo file in ordine di indice e la cartella tolta): non si modifica a mano.

Sezioni della documentazione: `overview`, `operations` (configurazione, rete, lotti e registri, build e release), `api` (struttura, endpoint ed errori, ricezione dei file, test), `web` (struttura, flusso di invio, sviluppo).

## Regole

- Documentazione, ledger e file del repository (README, CHANGELOG) in italiano; identificatori nel codice in inglese.
- Niente commenti nel codice salvo vincoli nascosti non deducibili; il "perché" va nella documentazione su Admiral, la storia nel ledger.
- Dopo ogni modifica a endpoint o DTO: aggiornare `#[utoipa::path]` e `openapi.rs`, poi `npm run api-gen`. Mai modificare a mano `apps/web/src/api/`.
- Errori dal server solo come codici `ERR_*` (`core/error_code.rs`), mai testi; ogni codice nuovo va tradotto in `apps/web/src/resources/locales/*.json` (`errors.*`).
- Verifiche: `cargo test` e `cargo clippy --all-targets` in `apps/api`; `npx tsc -b` e `npm run lint` in `apps/web`.
